# User guide

## Open a file or try the demo

Pass a file path at launch or choose **File > Open**. With no filename the app
reopens the last successfully opened file. On first run it opens a writable
copy of the fictional [demo](../fixtures/demo.todo) with priority grouping and
wrapping enabled. `--demo` reopens your private demo with any edits you made.
Use a fresh `--config-dir` to start with a clean copy.

```sh
cargo run --locked -- "/path/to/todo.txt"
cargo run --locked -- --demo --config-dir .local/my-profile
```

On Windows, [the project task-list launcher](HELP.md#project-task-list-launcher-windows)
opens this repository's generated todo.txt with its own preferences.

## Tasks and views

Use Ctrl-click to toggle a row and Shift-click to select a range. Paste one task
per line. Typing `+`, `@`, or `(` in the editor opens project, context, or
priority suggestions.

Sorting changes the view and preserves file order. With project or context
grouping, a task appears in every matching group and counts once in the
status bar. You can wrap long lines and enable alternating row colors in Options.
Links are clickable, due-today tasks are green, and overdue tasks are red.

Completing a task writes `x YYYY-MM-DD` and removes its priority. Toggling it
back to incomplete clears the completion date and leaves the priority blank.
Dates use the local calendar. Enter `today`, `tomorrow`, or a full or abbreviated
weekday. A named weekday always means a future date, even if it is seven days
from today. The app preserves `rec:` tags as text.

Options can add creation dates to new tasks and archive completed tasks
automatically. See [file safety and recovery](FILE-SAFETY.md#archive-and-create-files)
for archive behavior.

## Keyboard controls

List shortcuts apply while the editor is unfocused. Typing in the editor is
ordinary text entry. Enter saves. Options can require Ctrl+Enter. Escape cancels
editing. Up/Down selects a completion suggestion. Tab, Enter, or Space accepts
it, then the usual save shortcut saves the task.

| Action | Key |
| --- | --- |
| Open / create file | O or Ctrl+O / C or Ctrl+N |
| New / edit task | N / U, F2, or double-click |
| New task with priority suggestions | Shift+9 |
| Append / complete / delete | T / X / D, Delete, or Backspace |
| Archive / reload | A / . or F5 |
| Next / previous | J / K, or arrow keys |
| Select all / copy / paste | Ctrl+A / Ctrl+C / Ctrl+V |
| Copy one task to editor | Ctrl+Shift+C |
| Filters / clear / presets | F / 0 / 1–9 |
| Hide future / show hidden | Ctrl+T / Ctrl+H |
| Set priority | I |
| Raise / lower / clear priority | Alt+Up / Alt+Down / Alt+Left or Right |
| Set due / threshold date | S / Ctrl+S |
| Postpone due / threshold date | P / Ctrl+Alt+P |
| Shift due date ±1 day | Ctrl+Alt+Up or Down |
| Shift threshold date ±1 day | Ctrl+Up or Down |
| Remove due / threshold date | Ctrl+Alt+Left or Right / Ctrl+Left or Right |
| Sort file/alphabetical/completed/context/due/created/priority/project | Ctrl+0–7 |
| Options / help | F10 / ? |
| Print / print preview (Windows) | Ctrl+P / Ctrl+Shift+P |
| Toggle title-bar calendar (Windows task list) | Right Shift |
| Restore/minimize window (Windows or X11 tray mode) | Ctrl+Alt+M |

## Filters

Use one condition per line. All conditions must match. Text search is
case-insensitive by default. Prefix `-` to exclude matches.

```text
+example1
-DONE
-@waiting
due:active
```

This shows incomplete `+example1` tasks that lack `@waiting` and have a due date on
or before today. `DONE` and `-DONE` are uppercase completion tests.
`due:today`, `due:future`, `due:past`, and `due:active` are special date tests.
Minus prefixes invert them. `due:active` requires a due date.

Putting `+projectA` and `+projectB` on separate lines requires both projects
on the same task. Conditions use literal text or the special tests above.

Hide future tasks starts enabled and hides tasks with `t:` dates later than
today. Enable Show hidden tasks to reveal `h:1` tasks. Both switches keep their
current settings when you clear the text filter with `0`.

## Desktop features

- **Tray.** Enable tray mode in Options. Windows supports double-click to
  restore, Ctrl+Alt+M to hide or restore, and Exit in the tray icon's
  right-click menu. Close-to-tray requires a working icon. File > Exit quits
  even with close-to-tray enabled. If another app owns Ctrl+Alt+M, the tray
  remains available. On Linux, tray mode and Ctrl+Alt+M require X11 and a
  desktop with a StatusNotifierItem host. See [known gaps](PARITY.md) for Wayland.
- **Print.** On Windows, Ctrl+P opens the native printer dialog and
  Ctrl+Shift+P opens an HTML preview in the browser. On Linux, Ctrl+P opens
  the HTML table. The table shows Done, Created, Due, and Details for the
  visible tasks in the current sort and groups.
- **Calendar and fonts.** Help > Show Calendar toggles seven dates in the
  title bar. Options lets you choose the task font, weight, size, color, and
  effects. Windows uses the system font chooser.
- **Update notifications.** Enable Check for updates on startup in Options.
  When a newer stable GitHub release is available, Help > View New Release
  opens its page in your browser.

## Settings and logs

| Platform | Default settings directory |
| --- | --- |
| Windows | `%APPDATA%\todotxt.rs\config` |
| Linux | `$XDG_CONFIG_HOME/todotxt.rs` or `~/.config/todotxt.rs` |

The settings directory holds `settings.json`, `error.log`, `demo/todo.txt`,
and the last printable view, `print-preview.html`. Windows stores its window
layout in `native-window.json`. The portable frontend keeps its layout in its
application data directory by default, or in `window.ron` under an explicit
`--config-dir`. Preferences from todotxt.net need to be set again.

Optional debug logging records the startup version and command names or IDs.
Error messages can include file paths. Help > About shows the running version.
See [File safety and recovery](FILE-SAFETY.md) for recovery copies and save errors.
