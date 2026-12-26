
### Badges

[![English Readme](https://img.shields.io/badge/English-Readme-green?style=flat)](https://github.com/AmirMmdDev/tasker/blob/main/README.md)
[![Persian Readme](https://img.shields.io/badge/Persian-Readme-green?style=flat)](https://github.com/AmirMmdDev/tasker/blob/main/README-fa.md)

[![Download | Windows](https://img.shields.io/badge/Download-Windows-0078D6?style=flat&logo=windows&logoColor=white)](https://github.com/AmirMmdDev/tasker/releases/download/1.0.2/)

# Tasker

A local-first Windows desktop app for tasks, events and habits, built with Rust (`tao` + `wry` / WebView2) and an HTML/CSS/JavaScript UI.

## Features
- Tasks with priority, date, time, description and subtasks
- Weekly calendar with timed, all-day, daily and weekly events
- Eisenhower Matrix, Pomodoro timer and habit tracker
- Study section: courses, exam dates with countdown, focus timer with per-course study time and a weekly goal
- Gregorian or Persian (Jalali) calendar, switchable in Settings
- Custom lists, search and multiple profiles
- Shortcuts: `n` new task, `c` new event, `t` calendar this week
- Data stays on your computer (no cloud sync)

## Requirements
- Windows 10 or 11, 64-bit
- Microsoft Edge WebView2 Runtime (preinstalled on most systems)

## Installation
1. Run `Tasker-Setup.exe`. The build is unsigned, so SmartScreen may warn you (**More info → Run anyway**).
2. Choose the install folder and, optionally, a `.ico` file for the shortcuts.
3. Launch Tasker from the desktop or Start Menu.

## Usage
- **Quick task:** type in “Add a task” and press Enter.
- **Event:** click **New Event** or an empty calendar slot.
- **Edit or delete:** select an item and use the right panel.
- **Lists:** **New list** to create, ✎ to edit.
- **Settings:** name, profiles and Pomodoro durations.

## Data
Stored in `%APPDATA%\Tasker\tasks.json`. Close the app and copy this file to back it up. Uninstalling does not remove it. Profiles are not password-protected.

## Building from source
Requires Rust (with the `x86_64-pc-windows-gnu` target), MinGW-w64 and NSIS.

```
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
makensis installer\tasker.nsi
```

The installer is written to `installer\Tasker-Setup.exe`.

## Project structure
```
src/main.rs              window and data storage
ui/index.html            interface and app logic
installer/tasker.nsi     Windows installer script
```

## Known limitations
- No drag and drop, month view or invitations
- Editing or deleting a repeating event affects the whole series
- Not yet tested on a physical Windows machine
## Authors

- [@AmirMmdDev](https://github.com/AmirMmdDev)
- [@NYCDevM](https://github.com/NYCDevM)
