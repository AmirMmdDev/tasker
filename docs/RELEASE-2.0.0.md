# Tasker 2.0.0

A major update to the local-first Windows productivity and study workspace. No AI features or online account are required.

## Highlights
- Responsive, scrollable desktop layout; no full-screen requirement.
- Classic, Ring and animated Flip Clock for Focus and Pomodoro.
- Eight theme presets, custom appearance and Persian/RTL support.
- Dashboard, projects, search, archive, trash and undo/redo.
- Calendar views, study tools, habit tracking and productivity reports.
- Native SQLite workspace storage, legacy JSON migration and backups.

## Windows installation
Download `Tasker-2.0.0-Setup-x64.exe` from Assets and verify its SHA-256 using the accompanying checksum file. Windows 10/11 x64 and Microsoft Edge WebView2 Evergreen Runtime are required. If the runtime is missing, install it from Microsoft's official WebView2 site first.

Back up existing Tasker data before upgrading. The installer does not remove workspace files when uninstalling. The installer is unsigned unless the maintainers separately sign it. This draft must be smoke-tested on a real Windows system before publication; see `docs/IMPLEMENTATION.md` for remaining limitations.
