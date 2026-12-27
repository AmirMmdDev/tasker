# Tasker 2.0.0 — development candidate

Local-first productivity and study workspace. Original project: AmirMmdDev / NYCDevM. This package is a substantial source update to the provided 1.2.1 snapshot; it is **not** a signed or Windows-tested release. No AI or online account is required.

## Preview without building

Open `Tasker-preview.html` in a recent Edge/Chromium browser. It uses browser local storage instead of the Rust backend. Some browsers restrict `file://` storage or downloads; if so, run `python -m http.server 8000` in the project directory and open `http://localhost:8000/Tasker-preview.html`. Browser and native data are separate; use JSON export/import to transfer. For a refreshed preview after changing the UI, run `python ui/build.py`.

## Features implemented in the UI

- Dashboard, Inbox, global text search (including notes), task priorities/status, subtasks, labels, energy, estimated and actual time, dependency checks, projects, archive/trash/restore, undo/redo, group selection, list/board/timeline/Gantt, drag and drop.
- Gregorian and Jalali calendar: day, three-day, week, month, year and agenda; basic repeating rules, all-day and timed events, conflict warning, simple ICS import/export. Repeating events use supported rules; full RFC 5545 and timezone definitions are not implemented.
- Focus and study share one timer state per profile. Three selectable styles: Classic, Ring (remaining-time arc), Flip Clock (animated digits). Changing the appearance does not reset a session. Pomodoro/stopwatch, short and long breaks, task/course association, auto-next, five-minute start, sound, generated ambient noise, focus-only mode, session history, reload recovery.
- Habits: daily check-ins, numeric targets, frequency metadata, streak and heatmap; study: courses, exams, weekly goal, logs, class schedule, spaced review of flashcards, grades and simple study plan.
- Eight themes, custom accent, system light/dark theme, font size, corner rounding, panel width, animation speed, compact/reduced motion, live appearance preview, theme import/export; English/Persian UI and RTL. Some secondary labels remain English.
- Analytics, weekly summary, deadline radar, time budget, notes, CSV export and browser print/PDF, attachments (PDF/PNG/JPEG/WebP/TXT up to 2 MB each).
- Native code for SQLite transactional snapshot storage, existing JSON migration, daily/manual JSON backups, single-instance lock, IPC validation/save acknowledgement, native notifications, and `--portable`. The desktop backend is not build-tested in the supplied environment.

## Windows build

Requires Windows 10/11 x64, Microsoft Edge WebView2 Runtime, Rust stable (MSVC), Visual Studio C++ Build Tools, and NSIS (for installer). Use PowerShell from the project root:

```powershell
cargo test
cargo build --release
.\target\release\tasker.exe
# Optional installer:
Push-Location installer
makensis tasker.nsi
Pop-Location
```

The original lockfile is retained as a dependency baseline; new dependencies require Cargo to resolve/update it on the first build. Do not use `--locked` until a successful build regenerates it. The included GitHub Actions workflow runs UI checks, Windows tests, build and an unsigned NSIS package. It has not been run in this environment. No EXE is included. Only install unsigned builds you personally built or trust.

## Data migration and backup

Back up `%APPDATA%\Tasker\tasks.json` (or `%APPDATA%\NYCTasks\tasks.json`) before upgrading. The Rust layer imports an existing valid legacy file into `%APPDATA%\Tasker\tasker.sqlite3` without deleting the original. The UI normalizes legacy task IDs and profile data to schema 2. The database uses SQLite WAL/FULL and a validated JSON workspace snapshot (not a fully relational data model). Daily backups retain up to 30 days of snapshots under `backups`; manual backup JSON can also be exported from settings. If loading fails, UI enters read-only recovery mode. Import a verified backup to continue. Data are local and not encrypted. Portable mode `tasker.exe --portable` stores data in `TaskerData` alongside the executable, if writable. The app closes when its window is closed; reminders are not guaranteed when closed. On restart, a running focus timer resumes based on its deadline.

## Test and development

```sh
python ui/build.py
pip install playwright
python -m playwright install chromium
python tests/test_ui.py
```

UI tests mock the native IPC boundary, including legacy migration and all three timer styles. See `docs/IMPLEMENTATION.md` for precise scope and remaining work. The embedded desktop UI is assembled in `build.rs`; the HTML preview is generated from the same modules.

Authors of original Tasker: [AmirMmdDev](https://github.com/AmirMmdDev), [NYCDevM](https://github.com/NYCDevM).


## Release 2.0.0

Windows setup build and GitHub Releases workflow: [docs/RELEASE-BUILD.md](docs/RELEASE-BUILD.md).
