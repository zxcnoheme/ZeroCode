# ZeroCode - скрипт запуска и автоматизации
# Запуск: .\run.ps1

$ErrorActionPreference = "Stop"

$scriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$exePath = Join-Path $scriptDir "target\release\zerocode.exe"

Write-Host "=== ZeroCode Launcher ===" -ForegroundColor Cyan
Write-Host "Путь к EXE: $exePath" -ForegroundColor Gray

# Проверяем что бинарник существует
if (-not (Test-Path $exePath)) {
    Write-Host "ОШИБКА: Бинарник не найден! Сначала выполните: cargo build --release" -ForegroundColor Red
    exit 1
}

Write-Host "Бинарник найден. Запуск..." -ForegroundColor Green

# Запускаем приложение
Start-Process -FilePath $exePath -WorkingDirectory $scriptDir

Write-Host "Приложение запущено." -ForegroundColor Green
Write-Host ""
Write-Host "Интерфейс ZeroCode:" -ForegroundColor Cyan
Write-Host "  • Левая панель: Главная, Поиск сессий, Automations, Новая сессия, Настройки"
Write-Host "  • Центр: Чат с водяным знаком ZeroCode"
Write-Host "  • Строка ввода: 'Спроси что угодно, / — команды, @ — контекст…'"
Write-Host "  • Панель параметров: +, Build, модель, High, ↑ (отправка)"
Write-Host ""
Write-Host "Для отправки сообщения: введите текст и нажмите Enter или кнопку ↑"
Write-Host "Для настроек: нажмите 'Настройки' в левой панели"
Write-Host ""
Write-Host "Настройки сохраняются в: %APPDATA%\zerocode\settings.json"
