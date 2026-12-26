<#
.SYNOPSIS
    Удаляет всё, что Argentum оставил на этой машине.

.DESCRIPTION
    Ищет файлы браузера сам, показывает их размеры и удаляет — чтобы «а обновилось
    ли?» проверялось с чистого листа, а не поверх старого профиля.

    Что находится автоматически:

      * %LOCALAPPDATA%\Argentum — профиль: история (history.json), стартовая
        страница (pages\), кэш и куки (cache\), контейнеры (containers\);
      * %LOCALAPPDATA%\Programs\Argentum — установленная копия, если браузер
        когда-нибудь поставят установщиком (сейчас его нет, но папку проверяем);
      * ярлыки Argentum в «Пуска» и на рабочем столе;
      * с -Build — папка target\ в репозитории: exe, скопированные рядом с ним
        файлы CEF и скачанный дистрибутив Chromium (он живёт внутри target).

    По умолчанию трогается только профиль — это секунды. С -Build удаляется и
    сборка, но тогда следующая `cargo run -p argentum` снова качает CEF (~300 МБ)
    и собирает libcef_dll_wrapper заново (20–40 минут) — скрипт об этом
    предупреждает и считает объём заранее.

    Тулчейн (Rust, MSVC, CMake, Ninja) не трогается: это не файлы браузера, за
    них отвечает scripts/bootstrap.ps1.

.PARAMETER Build
    Снести ещё и target\ — «полный ноль», включая скачанный дистрибутив CEF.

.PARAMETER DryRun
    Ничего не удалять, только показать, что будет удалено и сколько это занимает.

.PARAMETER Force
    Не спрашивать подтверждения и закрыть запущенный браузер, если он открыт.

.EXAMPLE
    .\scripts\uninstall.ps1

.EXAMPLE
    .\scripts\uninstall.ps1 -DryRun

.EXAMPLE
    .\scripts\uninstall.ps1 -Build -Force
#>
#Requires -Version 5.1

[CmdletBinding()]
param(
    [switch]$Build,
    [switch]$DryRun,
    [switch]$Force
)

$ErrorActionPreference = 'Stop'
$RepoRoot = Split-Path -Parent $PSScriptRoot

function Write-Step($text) {
    Write-Host ''
    Write-Host "== $text" -ForegroundColor Cyan
}
function Write-Ok($text) { Write-Host "  [ok]     $text" -ForegroundColor Green }
function Write-Info($text) { Write-Host "  [есть]   $text" -ForegroundColor DarkGray }
function Write-Warn($text) { Write-Host "  [!]      $text" -ForegroundColor Yellow }
function Write-Bad($text) { Write-Host "  [ошибка] $text" -ForegroundColor Red }

function Format-Size($bytes) {
    if ($null -eq $bytes -or $bytes -le 0) { return '0 Б' }
    if ($bytes -ge 1GB) { return ('{0:N1} ГБ' -f ($bytes / 1GB)) }
    if ($bytes -ge 1MB) { return ('{0:N1} МБ' -f ($bytes / 1MB)) }
    if ($bytes -ge 1KB) { return ('{0:N0} КБ' -f ($bytes / 1KB)) }
    return "$bytes Б"
}

# Размер папки (или одного файла) целиком: без него непонятно, что теряешь.
function Get-Size($path) {
    try {
        $items = Get-ChildItem -LiteralPath $path -Recurse -Force -ErrorAction SilentlyContinue
        $sum = ($items | Measure-Object -Property Length -Sum).Sum
        if ($null -eq $sum) { return 0 }
        return [int64]$sum
    } catch {
        return 0
    }
}

$targets = New-Object System.Collections.Generic.List[object]

function Add-Target($path, $what) {
    if ([string]::IsNullOrWhiteSpace($path)) { return }
    if (-not (Test-Path -LiteralPath $path)) { return }
    $targets.Add([pscustomobject]@{
            Path = $path
            What = $what
            Size = (Get-Size $path)
        })
}

if (-not $IsWindows -and $env:OS -ne 'Windows_NT') {
    Write-Bad 'Скрипт для Windows: здесь профиль лежит в ~/.cache/Argentum, удаляй его руками.'
    exit 1
}

Write-Host 'Argentum: удаление файлов браузера' -ForegroundColor Cyan
Write-Host "Репозиторий: $RepoRoot"

# ── Что нашлось ───────────────────────────────────────────────────────────
Write-Step 'Ищу файлы Argentum'

Add-Target (Join-Path $env:LOCALAPPDATA 'Argentum') 'профиль: история, куки, контейнеры, страницы'
Add-Target (Join-Path $env:LOCALAPPDATA 'Programs\Argentum') 'установленная копия (появится с установщиком)'
Add-Target (Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Argentum.lnk') 'ярлык в «Пуск»'
$desktop = [Environment]::GetFolderPath('Desktop')
Add-Target (Join-Path $desktop 'Argentum.lnk') 'ярлык на рабочем столе'
Add-Target (Join-Path $desktop 'Argentum Browser.lnk') 'ярлык на рабочем столе'

if ($Build) {
    Add-Target (Join-Path $RepoRoot 'target') 'сборка: exe, копии CEF и скачанный дистрибутив Chromium'
} else {
    $build = Join-Path $RepoRoot 'target'
    if (Test-Path -LiteralPath $build) {
        Write-Info ("target\ есть ({0}) — останется, добавь -Build, чтобы снести и его" -f (Format-Size (Get-Size $build)))
    }
}

if ($targets.Count -eq 0) {
    Write-Host ''
    Write-Ok 'Нечего удалять: файлов Argentum не осталось.'
    exit 0
}

$total = 0
foreach ($target in $targets) { $total += $target.Size }

Write-Host "  Найдено: $($targets.Count)" -ForegroundColor Gray
foreach ($target in $targets) {
    Write-Host ("  {0,9}  {1}" -f (Format-Size $target.Size), $target.Path) -ForegroundColor White
    Write-Host ("             {0}" -f $target.What) -ForegroundColor DarkGray
}
Write-Host ("  Итого: {0}" -f (Format-Size $total)) -ForegroundColor White

if (-not $Build) {
    Write-Host ''
    Write-Host '  Профиль содержит логины и куки — вместе с ним уходит и вход на сайтах.' -ForegroundColor DarkGray
}

if ($DryRun) {
    Write-Host ''
    Write-Ok 'Это был -DryRun: ничего не удалено.'
    exit 0
}

# ── Браузер должен быть закрыт: Windows не даёт удалить работающий exe ────
Write-Step 'Проверяю, не запущен ли браузер'
$running = Get-Process -Name 'argentum-browser', 'argentum' -ErrorAction SilentlyContinue
if ($running) {
    if ($Force) {
        Write-Warn "браузер запущен ($($running.Count) процесс(ов)) — закрываю, как просили с -Force"
        $running | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 800
    } else {
        Write-Bad "браузер запущен ($($running.Count) процесс(ов)) — закрой окно и повтори, либо запусти с -Force"
        exit 1
    }
} else {
    Write-Ok 'браузер не запущен'
}

# ── Подтверждение ─────────────────────────────────────────────────────────
if (-not $Force) {
    Write-Host ''
    $answer = Read-Host "Удалить перечисленное ($(Format-Size $total))? [y/N]"
    if ($answer -notin @('y', 'Y', 'yes', 'д', 'Д', 'да')) {
        Write-Host 'Отменено, ничего не удалено.' -ForegroundColor Yellow
        exit 1
    }
}

# ── Удаление ──────────────────────────────────────────────────────────────
Write-Step 'Удаляю'
$failed = 0
foreach ($target in $targets) {
    try {
        Remove-Item -LiteralPath $target.Path -Recurse -Force -ErrorAction Stop
        Write-Ok "удалено: $($target.Path)"
    } catch {
        Write-Bad "не удалось удалить $($target.Path): $($_.Exception.Message)"
        $failed++
    }
}

# ── Проверка, что не осталось хвостов ─────────────────────────────────────
Write-Step 'Проверяю, что ничего не осталось'
$leftovers = @($targets | Where-Object { Test-Path -LiteralPath $_.Path })
if ($leftovers.Count -eq 0) {
    Write-Ok 'ни одного файла Argentum не осталось'
} else {
    foreach ($leftover in $leftovers) { Write-Bad "остался $($leftover.Path)" }
    Write-Warn 'закрой всё, что держит файлы (проводник, антивирус, второй экземпляр) и запусти скрипт ещё раз'
    exit 1
}

Write-Host ''
if ($failed -gt 0) {
    Write-Warn "$failed путь(ей) не удалось — см. ошибки выше"
    exit 1
}

Write-Host 'Готово.' -ForegroundColor Green
if ($Build) {
    Write-Host '  сборки больше нет, следующая сборка скачает CEF заново (20–40 минут):'
    Write-Host '  .\scripts\bootstrap.ps1 -Build'
} else {
    Write-Host '  запуск с чистого профиля:'
    Write-Host '  cargo run -p argentum'
}
exit 0
