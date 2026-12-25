# argentum

[![CI](https://github.com/ChizieVPN/argentum/actions/workflows/ci.yml/badge.svg)](https://github.com/ChizieVPN/argentum/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**A fast, customisable browser built on Chromium (CEF) and Rust.**

Браузер на Chromium через CEF, с логикой на Rust. Цель — чтобы человек,
привыкший к Google Chrome, просто открыл Argentum и продолжил работать: те же
сайты, те же хоткеи, те же закладки и история (импортируются из Chrome).

> **Статус: ранняя стадия.** Готово и покрыто тестами ядро логики
> (`argentum-core`). Окно на CEF ещё не написано — это этап M0 в
> [roadmap](#roadmap). Запустить браузер как приложение пока нельзя.

---

## Что уже работает

`crates/argentum-core` — «мозги» без единой строчки CEF, поэтому тесты идут
за секунды без дисплея и GPU:

| Модуль | Что делает |
|---|---|
| `url_bar` | разбирает ввод адресной строки: `example.com`, `localhost:3000`, `127.0.0.1:8080`, `[::1]:3000`, `сайт.рф` (IDN → punycode), `?запрос`, иначе — поиск. Схемы `javascript:`/`data:` в навигацию не пропускаются |
| `tabs` | вкладки: открытие (в т.ч. в фоне), закрытие с переходом фокуса на правого соседа, стек из 25 закрытых для `Ctrl+Shift+T`, циклическое переключение, drag-reorder, закреплённые вкладки |
| `history` | история с **frecency**-ранжированием (свежесть × `ln(1 + визиты)`) и приоритетом совпадения: хост > URL > заголовок |
| `bookmarks` | закладки: `Ctrl+D` (toggle), папки, поиск, массовый импорт с дедупликацией |
| `chrome_import` | импорт закладок из профиля Chrome (`Bookmarks`, JSON) и из HTML-экспорта (`chrome://bookmarks` → Export) |
| `shortcuts` | раскладка горячих клавиш 1:1 как в Chrome, с заменой `Ctrl` → `Cmd` на macOS (`Ctrl+Tab` остаётся `Ctrl`); сборка под macOS отложена |

`crates/argentum-cli` — временная консольная обвязка, чтобы проверять ядро
руками. Она исчезнет, когда появится CEF-оболочка.

## Быстрый старт

Нужен только Rust (stable, 1.85+):

```bash
git clone https://github.com/ChizieVPN/argentum.git
cd argentum
cargo test --workspace        # 70 юнит-тестов + 2 doc-теста, пара секунд
cargo run -p argentum-cli -- "rust browser"
```

Что должно произойти:

```text
$ cargo run -p argentum-cli -- "rust browser"
search  https://www.google.com/search?q=rust+browser  [google]  query="rust browser"

$ cargo run -p argentum-cli -- localhost:3000
url     http://localhost:3000/

$ cargo run -p argentum-cli -- --import-bookmarks ~/Downloads/bookmarks.html
recognised 42 bookmark(s)
  [Dev] Rust -> https://www.rust-lang.org/
  ...
stored 42 unique bookmark(s), skipped 0 duplicate(s)
folders: Dev, Fun
```

## Почему Chromium через CEF

| Вариант | Почему не он |
|---|---|
| `wry` / `tao` | системный WebView: WebView2 на Windows, WebKit на macOS и Linux. Сайты ведут себя по-разному, нет расширений Chrome, нет Chrome DevTools |
| Tauri 2 | то же, что `wry`, плюс лишний слой абстракции |
| Servo embedding | API нестабилен, ломается на реальных сайтах (банки, Google-сервисы, DRM) |
| `chromiumoxide` | управляет уже установленным Chrome по CDP — это не свой браузер |
| **CEF** | **выбран**: рендеринг 1:1 с Chrome, расширения, DevTools, импорт профиля, полный контроль над UI |

Производительность здесь — не «движок быстрее», а встроенный блокировщик
рекламы и трекеров на уровне `on_before_resource_load` в CEF: страницы грузятся
быстрее, чем в Chrome. Это стратегия Brave и главный дифференциатор продукта
(этап M2).

### Честные ограничения

Всё перечисленное нельзя «обойти» — это ограничения платформы, о них лучше
знать заранее:

- **DRM (Netflix, Spotify, Кинопоиск)** — нужен Widevine и отдельный договор с
  Google. Без него DRM-контент не играет.
- **Chrome Web Store** — распакованные расширения загружать программно можно,
  установка «в один клик» из магазина — нет.
- **Проприетарные кодеки (H.264/AAC)** — нужна сборка Chromium с
  `proprietary_codecs=true ffmpeg_branding=Chrome`, стандартная сборка CEF их не
  содержит.
- **Синхронизация с Google-аккаунтом** — недоступна; синхронизация будет своя.

## Структура

```text
argentum/
├── crates/
│   ├── argentum-core/     # чистая логика, без CEF -> быстрые юнит-тесты
│   └── argentum-cli/      # временная консольная обвязка
├── docs/
│   └── ui-architecture.md # разбор вариантов UI и рекомендация по стеку
└── .github/workflows/
    ├── ci.yml             # fmt + clippy -D warnings + test (ubuntu, windows)
    └── cef.yml            # сборка CEF-оболочки, только workflow_dispatch
```

Смысл разделения: CEF тянет сотни мегабайт зависимостей и требует GUI-тулчейн,
поэтому вся логика, которую можно протестировать, живёт в `argentum-core`.
CEF-оболочка (`crates/argentum`, этап M0) должна остаться тонкой: рендерить,
навигировать и спрашивать решения у ядра.

## Roadmap

| Этап | Объём | Критерий готовности |
|---|---|---|
| **M0** | Каркас CEF-оболочки: `cef::execute_process`, окно, `BrowserView`, адресная строка, навигация, кнопки назад/вперёд/обновить. UI — отдельный слой (`slint`) | Запускается и открывает `https://example.com` |
| **M1** | Вкладки поверх `TabManager`, омнибокс с подсказками из `History::search`, хоткеи из `shortcuts`, сохранение сессии | Повседневное использование |
| **M2** | Закладки, скачивания, настройки, **импорт из Chrome одним кликом**, блокировщик рекламы через `on_before_resource_load` (правила в формате ABP) | Дифференциатор «быстрее Chrome» |
| **M3** | Иконка, CI-сборки под Windows и Linux, GitHub Releases, README со скриншотами | Релиз для скачивания |

Сборка CEF-оболочки — это первое, что сломается на новой машине: crate `cef`
сам скачивает binary distribution CEF (сотни МБ, десятки минут). Нужны:

- **Linux**: `sudo apt install cmake build-essential libgtk-3-dev libnss3-dev libpulse-dev libasound2-dev`
- **Windows**: MSVC toolchain + CMake
- **macOS**: пока не цель (Xcode CLI tools + CMake, когда вернёмся — `xcode-select --install`)

## Лицензия

MIT — см. [LICENSE](LICENSE). © 2026 ChizieVPN.
