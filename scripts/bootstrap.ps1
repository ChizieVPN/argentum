<#
.SYNOPSIS
    Ставит на Windows всё, что нужно для сборки Argentum, и скачивает зависимости.

.DESCRIPTION
    Это «скачать всё» одной командой. Скрипт идемпотентный: то, что уже стоит,
    он только проверяет и не трогает.

    Что делает по шагам:

      1. Rust с toolchain'ом stable-x86_64-pc-windows-msvc (+ rustfmt, clippy);
      2. Visual Studio Build Tools 2022 с рабочей нагрузкой C++ (MSVC v143,
         Windows SDK) — компилятор, который ищет сам rustc;
      3. CMake и Ninja — их rustc не ищет, а crate `cef-dll-sys` собирает
         `libcef_dll_wrapper` именно ими, поэтому они должны быть в PATH;
      4. `LongPathsEnabled` в реестре — пути сборочной папки CEF длиннее 260
         символов иначе не создаются;
      5. `cargo fetch` — все крейты из Cargo.lock скачиваются заранее, чтобы
         сборка не простаивала на сети;
      6. `check-prereqs.ps1` — итоговая проверка, тот же вердикт, что и вручную.

    Ставит через winget. Visual Studio Build Tools и правка реестра требуют прав
    администратора: если их нет, скрипт ничего не сломает и напечатает готовую
    команду для окна от администратора.

.PARAMETER Build
    Сразу собрать оболочку (`cargo build -p argentum`). Первый раз это 20–40
    минут и ~300 МБ: crate `cef` качает дистрибутив Chromium и собирает
    `libcef_dll_wrapper` через CMake.

.EXAMPLE
    .\scripts\bootstrap.ps1

.EXAMPLE
    .\scripts\bootstrap.ps1 -Build

.NOTES
    Что именно проверяется и как чинить руками — docs/build-windows.md.
#>
#Requires -Version 5.1

[CmdletBinding()]
param(
    [switch]$Build
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot
$RegCommand = 'reg add "HKLM\SYSTEM\CurrentControlSet\Control\FileSystem" /v LongPathsEnabled /t REG_DWORD /d 1 /f'

function Write-Step($text) {
    Write-Host ''
    Write-Host "== $text" -ForegroundColor Cyan
}
function Write-Ok($text) { Write-Host "  [ok]   $text" -ForegroundColor Green }
function Write-Have($text) { Write-Host "  [есть] $text" -ForegroundColor DarkGray }
function Write-Warn($text) { Write-Host "  [!]    $text" -ForegroundColor Yellow }
function Write-Bad($text) { Write-Host "  [нет]  $text" -ForegroundColor Red }
function Write-Hint($text) { Write-Host "         $text" -ForegroundColor DarkGray }

function Find-Command($name) {
    $command = Get-Command $name -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    return $null
}

# winget дописывает PATH в реестр, но текущий процесс о нём не узнает — без
# этого rustc/cmake/ninja не нашлись бы до перезапуска терминала.
function Update-Path {
    $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    $user = [Environment]::GetEnvironmentVariable('Path', 'User')
    $cargo = Join-Path $env:USERPROFILE '.cargo\bin'
    $env:Path = (@($machine, $user, $cargo) | Where-Object { $_ }) -join ';'
}

function Install-Winget($id, $label, [string[]]$extra = @()) {
    if (-not $script:winget) {
        Write-Bad "$label — winget не найден, поставь вручную (docs/build-windows.md)"
        return $false
    }
    Write-Host "  -> winget install --id $id -e" -ForegroundColor Gray
    $arguments = @(
        'install', '--id', $id, '-e', '--source', 'winget',
        '--accept-source-agreements', '--accept-package-agreements',
        '--disable-interactivity'
    ) + $extra
    & winget @arguments
    if ($LASTEXITCODE -eq 0) {
        Update-Path
        Write-Ok "$label установлен"
        return $true
    }
    # Самые частые «не 0»: пакет уже стоит в другой редакции, winget просит
    # перезапуск или установщик вернул «требуется перезагрузка».
    # `${label}` with braces: `"$label:"` makes PowerShell look for a scope
    # named after the variable and fails to parse.
    Write-Warn "${label}: winget вернул код $LASTEXITCODE — проверь вручную (docs/build-windows.md)"
    Update-Path
    return $false
}

if (-not $IsWindows -and $env:OS -ne 'Windows_NT') {
    Write-Bad 'Скрипт только для Windows — Argentum сейчас собирается только там.'
    exit 1
}

$elevated = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole(
    [Security.Principal.WindowsBuiltInRole]::Administrator
)
$winget = Find-Command 'winget'

Write-Host 'Argentum: установка всего, что нужно для сборки' -ForegroundColor Cyan
Write-Host "Репозиторий: $RepoRoot"
if (-not $elevated) {
    Write-Hint 'запущено без прав администратора: Build Tools и реестр могут потребовать их'
}

# ── Rust ───────────────────────────────────────────────────────────────────
Write-Step 'Rust (toolchain MSVC)'
if (Find-Command 'rustc') {
    Write-Have "rustc $(& rustc --version)"
} else {
    Install-Winget 'Rustlang.Rustup' 'Rust (rustup)'
}

Update-Path
if (Find-Command 'rustup') {
    # `rustup default` сам скачает toolchain, если его ещё нет.
    & rustup default stable-x86_64-pc-windows-msvc 2>&1 | ForEach-Object { Write-Host "         $_" -ForegroundColor DarkGray }
    & rustup component add rustfmt clippy 2>&1 | ForEach-Object { Write-Host "         $_" -ForegroundColor DarkGray }
    Write-Ok "toolchain stable-x86_64-pc-windows-msvc + rustfmt + clippy"
} else {
    Write-Bad 'rustup не найден — поставь Rust с https://rustup.rs, закрой и открой терминал, запусти скрипт снова'
}

# ── MSVC ───────────────────────────────────────────────────────────────────
Write-Step 'Visual Studio Build Tools (компилятор MSVC)'
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vsPath = $null
if (Test-Path $vswhere) {
    $vsPath = & $vswhere -products * -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
}
if ($vsPath) {
    Write-Have "MSVC: $vsPath"
} else {
    Write-Warn 'MSVC не найден — ставлю Build Tools 2022 с нагрузкой C++ (несколько ГБ, это долго)'
    if (-not $elevated) {
        Write-Hint 'если winget попросит подтверждение UAC — разреши, иначе шаг пропустится'
    }
    Install-Winget 'Microsoft.VisualStudio.2022.BuildTools' 'Visual Studio Build Tools 2022' @(
        '--override',
        '--wait --quiet --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'
    )
}

# ── CMake и Ninja ──────────────────────────────────────────────────────────
# Без них сборка падает через 20 минут с «is `cmake` not installed?».
Write-Step 'CMake и Ninja (ими собирается libcef_dll_wrapper)'
if (Find-Command 'cmake') {
    Write-Have (& cmake --version | Select-Object -First 1)
} else {
    Install-Winget 'Kitware.CMake' 'CMake'
}
if (Find-Command 'ninja') {
    Write-Have "ninja $(& ninja --version)"
} else {
    Install-Winget 'Ninja-build.Ninja' 'Ninja'
}

# ── Длинные пути ───────────────────────────────────────────────────────────
Write-Step 'Длинные пути (сборочные пути CEF длиннее 260 символов)'
$longPathKey = 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem'
$longPaths = (Get-ItemProperty $longPathKey -Name LongPathsEnabled -ErrorAction SilentlyContinue).LongPathsEnabled
if ($longPaths -eq 1) {
    Write-Have 'LongPathsEnabled = 1'
} elseif ($elevated) {
    try {
        New-ItemProperty -Path $longPathKey -Name LongPathsEnabled -Value 1 -PropertyType DWord -Force | Out-Null
        Write-Ok 'LongPathsEnabled включён (нужна перезагрузка, чтобы подействовало на все процессы)'
    } catch {
        Write-Warn "не смог включить: $($_.Exception.Message)"
        Write-Hint $RegCommand
    }
} else {
    Write-Warn 'нет прав администратора — включи вручную в окне от администратора:'
    Write-Hint $RegCommand
}

# ── Зависимости ────────────────────────────────────────────────────────────
Write-Step 'Зависимости Rust (cargo fetch)'
Push-Location $RepoRoot
try {
    & cargo fetch
    if ($LASTEXITCODE -eq 0) {
        Write-Ok 'крейты из Cargo.lock скачаны в %USERPROFILE%\.cargo'
    } else {
        Write-Warn "cargo fetch вернул код $LASTEXITCODE — проверь сеть/PROXY и запусти снова"
    }
} finally {
    Pop-Location
}

# ── Итоговая проверка ──────────────────────────────────────────────────────
Write-Step 'Проверка окружения'
& (Join-Path $PSScriptRoot 'check-prereqs.ps1')
$verdict = $LASTEXITCODE

if ($verdict -ne 0) {
    Write-Host ''
    Write-Warn 'Чего-то не хватает. Чаще всего помогает: закрыть терминал, открыть новый (PATH обновится) и запустить скрипт ещё раз — он продолжит с того, что осталось.'
    Write-Hint '.\scripts\bootstrap.ps1'
    exit $verdict
}

Write-Host ''
Write-Host 'Всё на месте.' -ForegroundColor Green
Write-Host '  исключение в Defender для папки target\ и кэша CEF сильно ускорит сборку'
Write-Host '  (Параметры Windows → Безопасность → Защита от вирусов → Исключения)'
Write-Host ''

if ($Build) {
    Write-Step 'Сборка оболочки (первый раз 20–40 минут: качается CEF, ~300 МБ)'
    Push-Location $RepoRoot
    try {
        & cargo build -p argentum
    } finally {
        Pop-Location
    }
    if ($LASTEXITCODE -ne 0) {
        Write-Bad "сборка не удалась (код $LASTEXITCODE) — см. docs/build-windows.md"
        exit 1
    }
    Write-Host ''
    Write-Ok 'собрано: target\debug\argentum-browser.exe'
    Write-Host '  запуск:  .\target\debug\argentum-browser.exe'
    exit 0
}

Write-Host 'Дальше:' -ForegroundColor Green
Write-Host '  cargo run -p argentum          # окно браузера; первый раз — долго (качает CEF)'
Write-Host '  .\scripts\bootstrap.ps1 -Build # то же самое, но с прогрессом установки выше'
exit 0
