# Implementation status — Tasker 2.0.0 candidate

## Implemented and exercised in Chromium (mock IPC)

- Modular HTML/CSS/JavaScript with no external assets; responsive 3-panel design, offline system fonts, theme presets, RTL, settings, dashboard and search.
- Tasks, list/project CRUD, recoverable delete, archiving, undo/redo, date/status/energy filtering, task attributes, dependencies (single selectable dependency), grouped actions, project progress; board and calendar drag-and-drop code included.
- Classic, Ring, Flip Clock, shared timer UI, pause/resume/reset, short/long breaks, stopwatch, per-profile timer persistence, session logging, focus history; generated ambient noise and five-minute mode.
- Calendar modes, date conversion and repeating-event display; basic ICS I/O, simple conflict check. Study courses, exams, manual sessions, habits, notes, charts, flashcards/classes/grades/plan UI; not every edge case was covered in tests.
- Theme import/export, CSV, basic print/PDF via browser, JSON backup import/export, local attachment data.
- Tested scenarios: see `tests/test_ui.py` and `docs/test-results.txt`.

## Implemented in native source, NOT executed here

- Wry/Tao desktop shell, SQLite WAL workspace snapshot, migration from old JSON, daily/manual backup, corruption handling, single instance, IPC save acknowledgement, notifications using notify-rust, portable storage flag.
- Windows CI, NSIS script, build instructions. Cargo/Rust, Windows/WebView2 and NSIS are not installed in the execution environment, so no EXE or installer was generated and no native compile/runtime or performance benchmark is claimed. Cargo.lock is the original baseline and must be refreshed by Cargo.

## Remaining / partial relative to the original broad roadmap

- Full native tray/background scheduling when closed, OS-wide shortcuts, Always-on-top mini widget, native progress/jump list, desktop widget, startup integration, Windows Hello, window-state restore, native Mica/Acrylic, signed installer and secure auto-update.
- True multi-device synchronization, cloud accounts, collaborative sessions, Telegram/GitHub/Google Calendar/Outlook API integrations, plugin ecosystem. No AI features were added as requested.
- Relational/record-level SQLite schema, encrypted data and a full native recovery UI; current SQLite stores one versioned JSON snapshot. Native IPC and notification behavior need Windows testing. Backup snapshots are generated on saves while running, not by an external background service.
- Complete localization of secondary labels, keyboard accessibility audit, native high-DPI validation, advanced virtualized rendering and profiling (content-visibility and debounced search are in place).
- Full recurrence exceptions editing, multiple dependencies editor, nested subtasks, event resize handles, multi-day events, full iCalendar/timezone fidelity, Iran holiday library, multi-week/month habit targets and advanced analytics/reporting. Habit frequency is recorded; check-ins remain daily. Basic spaced repetition uses interval multipliers rather than a full learning algorithm. Audio ambience is generated noise, not recorded rain/cafe/forest audio.
- Some future-product ideas (shared focus, companion mobile, advanced reports, templates, rich Markdown editor, milestones, gamification and more) are intentionally left as future work rather than pretending to be implemented.
- No license was provided with the original ZIP; original authorship is preserved. Project owners should select a license before distribution.

## Decisions

Retained Rust + Tao + Wry and migrated the UI to modular vanilla JS, not TypeScript or a framework, to keep the build lightweight. Version number 2.0.0 is a development candidate label. Preserved original JSON; did not push to GitHub. All UI examples and screenshots are local demo data, not user data. The project owners should build/test on Windows and merge through a dedicated branch before replacing main.


## 2.0.0 release packaging

The UI and native title use version 2.0.0. The release script builds x64 Windows and the NSIS setup with a versioned filename and SHA-256. A successful tagged GitHub Actions build creates a draft release; neither the native build nor the setup has been executed in this environment. See `docs/RELEASE-BUILD.md`.
