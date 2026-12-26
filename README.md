# argentum

[![CI](https://github.com/ChizieVPN/argentum/actions/workflows/ci.yml/badge.svg)](https://github.com/ChizieVPN/argentum/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

**A fast, customisable browser built on Chromium (CEF) and Rust.**

Браузер на Chromium через CEF, с логикой на Rust. Цель — чтобы человек,
привыкший к Google Chrome, просто открыл Argentum и продолжил работать: те же
сайты, те же хоткеи, те же закладки и история (импортируются из Chrome).

> **Статус: ранняя стадия.** Готово ядро логики (`argentum-core`) и оболочка
> M0d: окно на Slint, панель вкладок и тулбар в стиле Firefox, Chromium (CEF)
> в области страницы, тема подстраивается под систему, **вкладки можно
> разводить по контейнерам** — одни и те же сайты под разными аккаунтами в
> одном окне, новая вкладка открывает свою стартовую страницу вместо
> `example.com`, а **адресная строка подсказывает из истории** — с ранжированием
> по частоте и свежести, как в Firefox. Это ещё не браузер на каждый день — нет
> закладок, страницы истории, настроек и блокировщика. Сборка требует Windows-тулчейна: см.
> [docs/build-windows.md](docs/build-windows.md).

---

## Что уже работает

`crates/argentum-core` — «мозги» без единой строчки CEF, поэтому тесты идут
за секунды без дисплея и GPU:

| Модуль | Что делает |
|---|---|
| `url_bar` | разбирает ввод адресной строки: `example.com`, `localhost:3000`, `127.0.0.1:8080`, `[::1]:3000`, `сайт.рф` (IDN → punycode), `?запрос`, иначе — поиск. Схемы `javascript:`/`data:` в навигацию не пропускаются |
| `tabs` | вкладки: открытие (в т.ч. в фоне), закрытие с переходом фокуса на правого соседа, стек из 25 закрытых для `Ctrl+Shift+T`, циклическое переключение, drag-reorder, закреплённые вкладки |
| `history` | история с **frecency**-ранжированием (свежесть × `ln(1 + визиты)`) и приоритетом совпадения: хост > URL > заголовок; сохраняется в JSON, хосты пересчитываются при загрузке (`HistoryRecord`) |
| `bookmarks` | закладки: `Ctrl+D` (toggle), папки, поиск, массовый импорт с дедупликацией |
| `chrome_import` | импорт закладок из профиля Chrome (`Bookmarks`, JSON) и из HTML-экспорта (`chrome://bookmarks` → Export) |
| `shortcuts` | раскладка горячих клавиш 1:1 как в Chrome, с заменой `Ctrl` → `Cmd` на macOS (`Ctrl+Tab` остаётся `Ctrl`); сборка под macOS отложена |
| `containers` | контейнеры как в Firefox Multi-Account Containers: имя, цвет, отдельный ключ кэша; переименование и смена цвета без потери кук, сохранение в `containers.json` по стабильным id. Две вкладки одного сайта в разных контейнерах — два разных аккаунта, куки не пересекаются |

`crates/argentum-cli` — временная консольная обвязка, чтобы проверять ядро
руками. Она исчезнет, когда появится CEF-оболочка.

## Быстрый старт

Ядро и UI собираются на любом Rust (stable, 1.95+), без CEF и без дисплея:

```bash
git clone https://github.com/ChizieVPN/argentum.git
cd argentum
cargo test                    # 82 юнит-теста + 3 doc-теста, пара секунд
cargo run -p argentum-cli -- "rust browser"
```

Запуск самой оболочки тянет CEF (сотни МБ, нужны MSVC + CMake + Ninja), поэтому
она вынесена из `default-members` и собирается явно. На Windows всё ставится
одной командой (Rust, MSVC, CMake, Ninja, длинные пути, `cargo fetch`):

```powershell
.\scripts\bootstrap.ps1          # один раз, ставит недостающее через winget
.\scripts\bootstrap.ps1 -Build   # то же + первая сборка (20–40 минут, качает CEF)
```

Если ставить нечего и хочется только проверить окружение — `check-prereqs.ps1`,
пошаговая инструкция и таблица типичных ошибок —
[docs/build-windows.md](docs/build-windows.md):

```powershell
.\scripts\check-prereqs.ps1
cargo run -p argentum        # окно Argentum + встроенная стартовая страница
```

Профиль браузера живёт отдельно от кода (`%LOCALAPPDATA%\Argentum`: история,
куки, контейнеры), поэтому обновления не ломают данные. Если нужно проверить
что-то **с чистого листа**, есть скрипт-деинсталлятор:

```powershell
.\scripts\uninstall.ps1 -DryRun   # только показать, что нашлось и сколько занимает
.\scripts\uninstall.ps1           # снести профиль, ярлыки, установленную копию
.\scripts\uninstall.ps1 -Build    # вдобавок target\ (exe + скачанный CEF), «полный ноль»
cargo run -p argentum              # и запустить как в первый раз
```

На Linux для сборки `argentum-ui` нужны dev-пакеты Slint (на Windows ничего
дополнительно не требуется):

```bash
sudo apt install pkg-config libfontconfig1-dev libfreetype6-dev libxkbcommon-dev \
     libgl1-mesa-dev libegl1-mesa-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev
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
│   ├── argentum-ui/       # chrome на Slint: тулбар, адресная строка, щит
│   ├── argentum/          # оболочка: окно Slint + CEF в области страницы
│   └── argentum-cli/      # временная консольная обвязка
├── docs/
│   ├── build-windows.md   # сборка оболочки: тулчейн, ошибки, что ожидать
│   ├── installer.md       # план установщика: варианты, размеры, подпись
│   └── ui-architecture.md # разбор вариантов UI и принятое решение
├── scripts/
│   ├── bootstrap.ps1      # ставит на Windows всё нужное и качает зависимости
│   ├── check-prereqs.ps1  # проверка тулчейна без установки
│   └── uninstall.ps1      # находит и удаляет все файлы браузера (чистый лист)
└── .github/workflows/
    ├── ci.yml             # fmt + clippy -D warnings + test (ubuntu, windows)
    └── cef.yml            # сборка CEF-оболочки, только workflow_dispatch
```

Смысл разделения: CEF тянет сотни мегабайт зависимостей и требует GUI-тулчейн,
поэтому вся логика, которую можно протестировать, живёт в `argentum-core`, а
интерфейс — в `argentum-ui` (только Slint, компилируется за секунды).
`crates/argentum` — тонкий слой: держит окно, встраивает CEF дочерним окном под
тулбаром, прокачивает его message loop и спрашивает решения у ядра.

## Roadmap

| Этап | Объём | Критерий готовности |
|---|---|---|
| **M0a** | Каркас: окно Slint, тулбар в стиле Firefox Proton, адресная строка, навигация, назад/вперёд/обновить, CEF дочерним окном | Запускается и открывает `https://example.com` ✅ |
| **M0b** | Вкладки: панель в стиле Proton, открытие/закрытие, `Ctrl+T`/`Ctrl+W`/`Ctrl+Tab`, `Ctrl+Shift+T`, тёмная тема по системе | Переключение между сайтами ✅ |
| **M0c** | Контейнеры: сессии на вкладку (`RequestContext` + свой `cache_path` на контейнер), цветная метка в панели, меню «новая вкладка в контейнере» | Два аккаунта одного сайта в одном окне ✅ |
| **M0d** | Стартовая страница: `start.html` вшита в бинарник, при каждом запуске пишется в `%LOCALAPPDATA%\Argentum\pages\`, новая вкладка открывает её вместо `example.com`; `scripts/bootstrap.ps1` ставит тулчейн одной командой; бинарник переименован в `argentum-browser.exe`, чтобы Discord не принимал его за MMORPG Argentum Online | Новая вкладка — своя страница ✅ |
| **M1a** | Омнибокс: подсказки из `History::search`, `↓`/`↑`/`Esc`, выдвижение страницы вниз; история сохраняется в `%LOCALAPPDATA%\Argentum\history.json`; `F11` — полный экран без хрома, окно наконец разворачивается (фиксированный размер в разметке делал его нерастягиваемым) | Адресная строка угадывает по истории ✅ |
| **M1** | Перетаскивание вкладок, хоткеи из `shortcuts` из любого места окна (сделано), хоткеи контейнеров и их файл на диске (сделано), сохранение сессии, окно управления контейнерами (создание/переименование/удаление), иконка в трее | Повседневное использование |
| **M2** | Закладки, скачивания, настройки, **импорт из Chrome одним кликом**, блокировщик рекламы через `on_before_resource_load` (правила в формате ABP) | Дифференциатор «быстрее Chrome» |
| **M3** | Иконка, установщик Inno Setup (per-user, без UAC) и портативный zip, CI-сборки под Windows и Linux, GitHub Releases, README со скриншотами. План и честные цены — [docs/installer.md](docs/installer.md) | Релиз для скачивания |

Сборка CEF-оболочки — это первое, что сломается на новой машине: crate `cef`
сам скачивает binary distribution CEF (сотни МБ, десятки минут) и собирает
`libcef_dll_wrapper` через CMake. Пошаговая инструкция, проверки тулчейна и
таблица типичных ошибок — в [docs/build-windows.md](docs/build-windows.md).
macOS пока не цель.

## Лицензия

MIT — см. [LICENSE](LICENSE). © 2026 ChizieVPN.
