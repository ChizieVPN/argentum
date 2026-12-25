# Сборка Argentum на Windows

Единственная платформа, которая поддерживается прямо сейчас. Всё, что описано
ниже, проверяется на CI (`CEF shell build`) и на твоей машине: в песочнице, где
пишется код, тулчейна нет, поэтому первый настоящий запуск — твой.

## Что нужно один раз поставить

1. **Rust (MSVC, stable)**
   ```powershell
   rustup default stable-x86_64-pc-windows-msvc
   rustup component add rustfmt clippy
   ```
   Минимальная версия — 1.95 (её требует Slint 1.19).

2. **Visual Studio Build Tools 2022** с компонентом **«Desktop development with C++»**.
   Внутри должны быть отмечены:
   - MSVC v143 (x64/x86 build tools)
   - Windows 11 SDK (или Windows 10 SDK)
   - **CMake** — нужен для сборки `libcef_dll_wrapper`
   - **Ninja** — CMake-генератор, который использует сборка CEF

   Проверка, что всё на месте (в «Developer PowerShell for VS 2022»):
   ```powershell
   cmake --version   # 3.20 или новее
   ninja --version   # 1.10 или новее
   cl                # компилятор MSVC
   ```

3. **Длинные пути** (километровые пути CEF-сборки иначе упираются в лимит 260):
   ```powershell
   reg add "HKLM\SYSTEM\CurrentControlSet\Control\FileSystem" /v LongPathsEnabled /t REG_DWORD /d 1 /f
   ```

4. **Исключение в Defender** для папки `target` и кэша CEF — иначе каждая
   инкрементальная сборка будет в разы медленнее.

Свободного места: ~5 ГБ (CEF-дистрибутив + `libcef_dll_wrapper` + `target`).

## Сборка и запуск

```powershell
git clone https://github.com/ChizieVPN/argentum.git
cd argentum
cargo test                       # быстрые тесты ядра и UI, CEF не нужен
cargo run -p argentum            # сама оболочка, первый раз — долго
```

Что происходит на первом `cargo run -p argentum`:

1. crate `cef-dll-sys` скачивает binary distribution CEF (несколько сотен МБ,
   версия берётся из `Cargo.toml` — сейчас `158.1.1+158.0.7`);
2. CMake собирает `libcef_dll_wrapper` из исходников (десятки минут на первый раз);
3. runtime-файлы CEF (`libcef.dll`, `chrome_elf.dll`, `icudtl.dat`, `*.pak`,
   `locales/`) копируются рядом с `argentum.exe` в `target\debug\`;
4. запускается окно Argentum.

Повторные сборки идут секунды. Кэш CEF лежит в профиле пользователя; если
дистрибутив уже есть локально, путь к нему можно указать переменной `CEF_PATH`
(и добавить `%CEF_PATH%` в `PATH`, чтобы `argentum.exe` находил `libcef.dll`).

## Что должно получиться

Окно Argentum 1200×800: строка с кнопками «назад / вперёд / обновить»,
адресная строка-пилюля со щитом блокировщика слева и заглушкой звезды справа,
под ней — страница `https://example.com`, отрисованная Chromium. Заголовок
окна меняется на заголовок страницы, кнопки «назад/вперёд» активируются по
истории, `Enter` в адресной строке навигирует, текст без точек уходит в поиск.

## Если не собирается

| Симптом | Причина и что делать |
|---|---|
| `failed to find cmake` / `ninja: not found` | Build Tools без CMake/Ninja — доустановить в Visual Studio Installer или `winget install Kitware.CMake Ninja-build.Ninja` |
| `libcef_dll_wrapper` падает на компиляции | Не тот toolchain: нужен `stable-x86_64-pc-windows-msvc`, не `gnu` |
| `The specified path, file name, or both are too long` | Не включён `LongPathsEnabled` (см. выше) или проект лежит в глубокой папке — перенести ближе к корню диска |
| Окно есть, страница белая | Открой `target\debug\argentum.exe` из проводника (не через `cargo run`) и посмотри консоль: CEF пишет `debug.log` рядом с exe |
| `failed to launch the renderer process` | `--type=renderer` не находит `libcef.dll` — запускать бинарник из его папки |
| Антивирус ругается на `libcef.dll` | Ложное срабатывание на сборку CEF; добавить папку в исключения |
| `error: rustc 1.xx is not supported` | Обновить: `rustup update stable` |

## Чего в M0a ещё нет

Это каркас, а не браузер на каждый день:

- одна вкладка, без панели вкладок;
- нет закладок, истории в UI, настроек, скачиваний;
- щит блокировщика нарисован, но не блокирует (это M2);
- нет песочницы Chromium (`--no-sandbox`): она требует отдельного
  `bootstrap.exe` в релизной упаковке;
- нет DRM (Widevine), нет установки расширений в один клик, нет синхронизации.

## Настройки CEF, которые сейчас включены

| Настройка | Зачем |
|---|---|
| `external_message_pump = 1` | главный цикл принадлежит Slint, CEF «протягивается» таймером каждые 8 мс |
| `no_sandbox = 1` | песочница Chromium отключена до релизной упаковки с `bootstrap.exe` |
| `cache_path = %LOCALAPPDATA%\Argentum\cache` | куки и логины переживают перезапуск |
| `runtime_style = ALLOY` + `--use-alloy-style` | CEF отдаёт только область страницы, chrome рисует Slint |
