# 🖥️ Dream Terminal - Windows Console

[![Rust](https://img.shields.io/badge/Rust-1.70%2B-orange.svg)](https://www.rust-lang.org/)
[![Windows](https://img.shields.io/badge/Windows-10%2B-blue.svg)](https://www.microsoft.com/windows)
[![License](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)
[![Release](https://img.shields.io/badge/Release-v1.0.0-brightgreen.svg)](https://github.com/Agastiyar/dream-terminal/releases)

**Dream Terminal** - современная консоль для Windows, написанная на Rust, с поддержкой UTF-8, прозрачности, полноэкранного режима и множеством горячих клавиш. Стильная замена стандартному cmd.exe с сохранением полной совместимости.

## ✨ Возможности

### 🎨 Интерфейс
- **Прозрачность окна** (F12: 100% → 70% → 30%)
- **Полноэкранный режим** (F11: Обычный → Максимизация → Полный экран)
- **Изменение размера окна** мышью
- **Системный шрифт** Consolas с автонастройкой

### ⌨️ Горячие клавиши
| Клавиша | Действие |
|---------|----------|
| `F1` | Показать справку |
| `F2` | Инвертировать цвета (0F ↔ F0) |
| `F11` | Цикл: Обычный → Максимизация → Полный экран |
| `F12` | Цикл прозрачности: 100% → 70% → 30% |
| `Esc` | Очистить экран |
| `Tab` | Автодополнение из истории |
| `↑/↓` | Навигация по истории команд |
| `Home/End` | Начало/конец строки |
| `Ctrl+C` | Прервать ввод |
| `Alt+F4` | Закрыть терминал |

### 🛠️ Встроенные команды
| Команда | Описание |
|---------|----------|
| `help`, `?` | Показать справку |
| `cls` | Очистить экран |
| `echo <текст>` | Вывести текст |
| `color <бг><фг>` | Изменить цвет (0-F). Защита от "плохих" цветов |
| `cd <путь>` | Сменить директорию |
| `dir` | Содержимое папки (с размерами) |
| `type <файл>` | Вывести содержимое файла |
| `time` | Текущее время |
| `date` | Текущая дата |
| `ver` | Версия системы |
| `exit`, `quit` | Выход |

Ctrl+S = в начало строки
Ctrl+A = выделить всё и скопировать
Ctrl+C = копировать (или прервать если строка пуста)
Ctrl+V = вставить
Ctrl+E — в конец строки (через End)
Ctrl+L — очистить экран
Ctrl+D — выход из терминала
Ctrl+K — удалить до конца строки
Ctrl+U — удалить до начала строки
Ctrl+W — удалить предыдущее слово



### 🌈 Цветовые схемы
- Полная поддержка 16 цветов Windows Console
- Автоисправление: при `color 00` или `color 77` автоматически устанавливается `0F`
- Инвертирование цветов по F2 (фон ↔ текст)

### 📋 Буфер обмена и мышь
- **Выделение мышью** и копирование
- **Правая кнопка мыши** - вставка из буфера
- **Ctrl+Колесико** - изменение размера шрифта
- **Скроллинг** для просмотра истории вывода

### 🚀 Запуск внешних программ
- **cmd, powershell, python, node** - открываются в новом окне
- **notepad, calc, mspaint** - системные приложения в новом окне
- Все остальные команды выполняются через `cmd /C` в текущем окне

### 📂 Поддержка аргументов
```batch
# Запуск в указанной директории
DreamTerminal.exe "C:\MyProject"

# Запуск с выполнением команды
DreamTerminal.exe "C:\MyProject" "dir /w"

# Из bat-файла с правами администратора
powershell -Command "Start-Process 'DreamTerminal.exe' -Verb RunAs -ArgumentList '\"%~dp0\"'"

📦 Установка
Из релизов

    Скачайте DreamTerminal.exe из Releases

    Скопируйте в C:\Windows\System32\ для глобального доступа

    Готово! Запускайте DreamTerminal из любого места

Из исходников
bash

git clone https://github.com/Agastiyar/dream-terminal.git
cd dream-terminal
cargo build --release

🔧 Требования

    Windows 10 или новее

    Rust 1.70+ (для сборки из исходников)

📝 Особенности реализации

    9000 строк буфера для хранения истории вывода

    UTF-8 кодировка для полной поддержки Unicode

    Защита от "нечитаемых" цветов: при совпадении цвета фона и текста автосброс на 0F

    Быстрое редактирование: вставка и выделение мышью

    Фиксированный стартовый размер 120x30 символов

🆚 Сравнение с cmd.exe
Возможность	cmd.exe	Dream Terminal
Прозрачность	❌	✅ (F12)
Полный экран	❌	✅ (F11)
UTF-8	Частично	✅ Полная
Инвертирование цвета	❌	✅ (F2)
Защита от плохих цветов	❌	✅
📄 Лицензия

MIT License - делайте что хотите, только сохраняйте копирайт.
🤝 Участие в разработке

Pull request'ы приветствуются! Для крупных изменений сначала создайте issue для обсуждения.
⭐ Поддержка

Поставьте звезду на GitHub, если проект вам понравился!

Dream Terminal - терминал, который вы заслуживаете. Красивый, быстрый, функциональный. 🚀
text


Название **Dream Terminal** отличное! Можете также добавить подзаголовок:
- "Dream Terminal - The Windows Console You Deserve"
- "Dream Terminal - Modern Windows Command Line"
- "Dream Terminal - Where Windows Console Meets Beauty"

создать bat-файл для запуска с правами администратора:

run_dream_terminal.bat:
batch

@echo off
set "SCRIPT_DIR=%~dp0"
set "SCRIPT_DIR=%SCRIPT_DIR:~0,-1%"

:: Запускаем Dream Terminal с правами администратора
:: Передаем директорию как первый аргумент
powershell -Command "Start-Process 'C:\Windows\System32\dream-terminal.exe' -Verb RunAs -ArgumentList '\`\"%SCRIPT_DIR%\`\"'"

run_dream_terminal_with_cmd.bat:
batch

@echo off
set "SCRIPT_DIR=%~dp0"
set "SCRIPT_DIR=%SCRIPT_DIR:~0,-1%"

:: Запускаем Dream Terminal с правами администратора и командой
powershell -Command "Start-Process 'C:\Windows\System32\dream-terminal.exe' -Verb RunAs -ArgumentList '\`\"%SCRIPT_DIR%\`\", \`\"dir /w\`\"'"

Альтернативный способ через cmd (более надежный):
batch

@echo off
set "SCRIPT_DIR=%~dp0"
set "SCRIPT_DIR=%SCRIPT_DIR:~0,-1%"

:: Используем runas для запуска от администратора
runas /user:Administrator "C:\Windows\System32\dream-terminal.exe \"%SCRIPT_DIR%\""

Если runas не работает, можно использовать wmic:
batch

@echo off
set "SCRIPT_DIR=%~dp0"
set "SCRIPT_DIR=%SCRIPT_DIR:~0,-1%"

wmic process call create "C:\Windows\System32\dream-terminal.exe \"%SCRIPT_DIR%\""

Объяснение аргументов:

    %SCRIPT_DIR% - первый аргумент: путь к директории для установки как текущей

    dir (опционально) - второй и последующие аргументы: команда для выполнения при запуске

    Батник может передать путь к директории как первый аргумент

    Батник может передать команду как второй аргумент

    mini.exe установит переданную директорию как текущую перед запуском

Примеры использования в bat-файлах:
batch

:: Просто запуск в нужной директории
mini.exe "C:\MyProject"

:: Запуск с командой
DreamTerminal.exe "C:\MyProject" "dir /w"

:: Запуск из директории батника
DreamTerminal.exe "%~dp0" "echo Hello from batch!"

gitignore

# Rust
/target/
**/*.rs.bk
*.pdb

# IDE
.vscode/
.idea/
*.swp
*.swo

# OS
.DS_Store
Thumbs.db

# Build artifacts
*.exe
*.dll
*.so
*.dylib

# Cargo
Cargo.lock

