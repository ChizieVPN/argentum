<#
.SYNOPSIS
    Проверяет, что на этой машине есть всё для сборки Argentum.

.DESCRIPTION
    Сборка оболочки требует MSVC, CMake и Ninja: crate `cef-dll-sys` собирает
    `libcef_dll_wrapper` через CMake с генератором Ninja. Rust умеет находить
    компилятор MSVC сам, а вот cmake и ninja он ищет в PATH — и падает через
    двадцать минут с «is `cmake` not installed?». Этот скрипт говорит об этом
    сразу и показывает, что именно поставить.

.PARAMETER Install
    Поставить отсутствующие CMake и Ninja через winget (без прав администратора
    не получится, winget спросит подтверждение).

.EXAMPLE
    .\scripts\check-prereqs.ps1

.EXAMPLE
    .\scripts\check-prereqs.ps1 -Install
#>
[CmdletBinding()]
param(
    [switch]$Install
)

$ErrorActionPreference = 'Stop'
$problems = 0

function Write-Ok($text) { Write-Host "  [ok]   $text" -ForegroundColor Green }
function Write-Miss($text) { Write-Host "  [нет]  $text" -ForegroundColor Red; $script:problems++ }
function Write-Warn($text) { Write-Host "  [!]    $text" -ForegroundColor Yellow }

function Find-Command($name) {
    $command = Get-Command $name -ErrorAction SilentlyContinue
    if ($command) { return $command.Source }
    return $null
}

Write-Host "Argentum: проверка окружения" -ForegroundColor Cyan
Write-Host ""

# ── Rust ────────────────────────────────────────────────────────────────────
Write-Host "Rust"
$rustc = Find-Command 'rustc'
if ($rustc) {
    $version = & rustc -vV
    $hostLine = ($version | Select-String '^host:').ToString()
    $host = $hostLine -replace '^host:\s*', ''
    if ($host -like '*msvc*') {
        Write-Ok "rustc $(& rustc --version), $host"
    } else {
        Write-Miss "toolchain $host — нужен MSVC: rustup default stable-x86_64-pc-windows-msvc"
    }
} else {
    Write-Miss "rustc не найден — поставь Rust с https://rustup.rs"
}

if (Find-Command 'cargo') {
    Write-Ok "cargo $(& cargo --version)"
} else {
    Write-Miss "cargo не найден"
}

if ($rustc) {
    $components = & rustup component list --installed 2>$null
    foreach ($component in @('rustfmt', 'clippy')) {
        if ($components -match $component) { Write-Ok "$component установлен" }
        else { Write-Warn "$component не установлен: rustup component add $component" }
    }
}
Write-Host ""

# ── Компилятор MSVC ────────────────────────────────────────────────────────
Write-Host "Visual Studio Build Tools (MSVC)"
$vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
$vsPath = $null
if (Test-Path $vswhere) {
    $vsPath = & $vswhere -products * -latest -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2>$null
}
if ($vsPath) {
    Write-Ok "MSVC найден: $vsPath"
} else {
    Write-Miss "нет MSVC — Visual Studio Installer → Build Tools 2022 → 'Desktop development with C++' (MSVC v143 + Windows SDK)"
}
Write-Host ""

# ── CMake ──────────────────────────────────────────────────────────────────
Write-Host "CMake (libcef_dll_wrapper собирается им)"
$cmake = Find-Command 'cmake'
$cmakeFromVs = $null
if (-not $cmake -and $vsPath) {
    $candidate = Join-Path $vsPath 'Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin\cmake.exe'
    if (Test-Path $candidate) { $cmakeFromVs = $candidate }
}
if ($cmake) {
    Write-Ok "cmake в PATH: $(& cmake --version | Select-Object -First 1)"
} elseif ($cmakeFromVs) {
    Write-Miss "cmake есть в Visual Studio, но не в PATH: $cmakeFromVs — добавь в PATH или 'winget install Kitware.CMake'"
} else {
    Write-Miss "cmake не найден — 'winget install --id Kitware.CMake -e' (или компонент 'C++ CMake tools for Windows' в Visual Studio Installer)"
}
Write-Host ""

# ── Ninja ──────────────────────────────────────────────────────────────────
Write-Host "Ninja (генератор сборки для CMake)"
$ninja = Find-Command 'ninja'
$ninjaFromVs = $null
if (-not $ninja -and $vsPath) {
    $candidate = Join-Path $vsPath 'Common7\IDE\CommonExtensions\Microsoft\CMake\Ninja\ninja.exe'
    if (Test-Path $candidate) { $ninjaFromVs = $candidate }
}
if ($ninja) {
    Write-Ok "ninja в PATH: $(& ninja --version)"
} elseif ($ninjaFromVs) {
    Write-Miss "ninja есть в Visual Studio, но не в PATH: $ninjaFromVs"
} else {
    Write-Miss "ninja не найден — 'winget install --id Ninja-build.Ninja -e'"
}
Write-Host ""

# ── Длинные пути ───────────────────────────────────────────────────────────
Write-Host "Длинные пути и место на диске"
$longPaths = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\FileSystem' -Name LongPathsEnabled -ErrorAction SilentlyContinue).LongPathsEnabled
if ($longPaths -eq 1) {
    Write-Ok "LongPathsEnabled = 1"
} else {
    Write-Warn "LongPathsEnabled не включён — сборка CEF может упереться в лимит 260 символов:
           reg add `"HKLM\SYSTEM\CurrentControlSet\Control\FileSystem`" /v LongPathsEnabled /t REG_DWORD /d 1 /f"
}

$drive = (Get-Item $PSScriptRoot).PSDrive
$freeGb = [math]::Round((Get-PSDrive $drive.Name).Free / 1GB, 1)
if ($freeGb -lt 6) {
    Write-Warn "свободно $freeGb ГБ на $($drive.Name): — для CEF и target нужно ~6 ГБ"
} else {
    Write-Ok "свободно $freeGb ГБ на $($drive.Name):"
}
Write-Host ""

# ── Итог ───────────────────────────────────────────────────────────────────
if ($problems -eq 0) {
    Write-Host "Всё на месте. Дальше:" -ForegroundColor Green
    Write-Host "  cargo run -p argentum"
    exit 0
}

Write-Host "Не хватает $problems компонент(ов)." -ForegroundColor Red

if ($Install) {
    if (Find-Command 'winget') {
        Write-Host ""
        Write-Host "Ставлю CMake и Ninja через winget..." -ForegroundColor Cyan
        winget install --id Kitware.CMake -e --accept-source-agreements --accept-package-agreements
        winget install --id Ninja-build.Ninja -e --accept-source-agreements --accept-package-agreements
        Write-Host ""
        Write-Host "Готово. Закрой это окно и открой новое (PATH обновится), затем:" -ForegroundColor Yellow
        Write-Host "  .\scripts\check-prereqs.ps1"
        Write-Host "  cargo run -p argentum"
    } else {
        Write-Host "winget не найден — поставь CMake и Ninja вручную (см. docs/build-windows.md)." -ForegroundColor Yellow
    }
} else {
    Write-Host "Что делать — в таблице ниже или в docs/build-windows.md. Можно сразу:"
    Write-Host "  .\scripts\check-prereqs.ps1 -Install"
}

exit 1
