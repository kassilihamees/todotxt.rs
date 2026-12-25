# Progress

## Affected-computer storage probe (2026-10-09)

- The maintainer clarified that failures are on another computer. Earlier
  observations of processes, executable paths and volume junctions on this
  development machine do not explain that computer's errors.
- A subsequent affected-machine log confirms native 0.1.2-dev caught a save
  verification failure and retained recovery snapshots. Staging verification
  passed; destination read-back after replacement mismatched. The cause remains
  unresolved, and this is not an old-build explanation for that attempt.
- Added a standalone storage probe that creates only new fictional files in a
  unique directory. Compare direct writes, the current tempfile persistence,
  normal-file renames and Windows ReplaceFile; check immediate/delayed bytes.
  Retain a report separately under the user's local data directory. Neither
  task contents nor existing filenames enter the report.
- Added expected/read byte counts to save-verification errors. No automatic
  retry, in-place fallback, live-file test or cloud-cache reconfiguration.
- Formatting, 30 task/file tests and strict all-target Clippy pass on Windows.
  Diagnostic release build and ordinary-local-storage control pass; affected
  machine results and rclone version/mount options are still required.
- Documented transport/run instructions and limits in STORAGE-DIAGNOSTICS.md.
  The v0.1.2-dev prerelease is diagnostic only, with no GUI application binary
  and no claim that mounted saving has been repaired.

## Delayed empty reload and build identification (2026-10-09)

- A further report showed completion followed by reload within a second and
  an empty task list, plus a Windows executable-load error. Marked both public
  milestones with unresolved mounted-file warnings. Do not claim the underlying
  filesystem corruption has been fixed.
- The app found running initially was the older default release build, not
  either published ZIP. It later exited. The reported executable copy was
  absent at inspection. Its proposed SSD location resolves through ordinary
  NTFS junction/volume mounts; the task-file volume is FUSE-rclone. The two
  errors cannot yet be attributed to one cause.
- Reload now reads a candidate once and refuses unexpected empty/whitespace-only
  content before replacing the loaded document, for both frontends and explicit
  Reload. Keep tasks, selection and drafts; pause automatic refresh and preserve
  last verified bytes in an independent local recovery snapshot. File > Open
  remains available for intentionally empty files.
- Development version is 0.1.2-dev. About and optional startup logging expose
  the actual version; debug events record verified save sizes and reload outcomes
  without task text or file paths.
- Added delayed-empty document/controller regressions and a real native GUI
  simulation of successful save followed by a later empty read. The GUI retains
  task rows after the error is dismissed, pauses refresh, and logs refusal.
- Formatting, 30 task/file tests, seven portable GUI tests, strict Clippy for
  both frontends, optimized build and extended native smoke pass on Windows.
  A new versioned copy in the requested SSD folder matched SHA-256 and launched
  through Windows successfully using --help, without opening any task file.
  The full native smoke also passed from that SSD executable copy. No per-file
  v0.1.1 recovery copies were found for the supplied mounted task-file path;
  this supports the older-build observation but does not establish the save cause.
- This is a development build with a protective reload fix, not a third stable
  release or proof of safe mounted saving. Live task files remain untouched.

## Mounted-save safety update (2026-10-09)

- A real-file completion on a Windows rclone mount was reported to immediately
  leave the source empty, with auto archive off and auto refresh on. Prior
  mount validation covered loading, not real mounted saves. Marked v0.1.0 as
  a prerelease with a critical warning; its tag/source state remain unchanged.
- Isolated old-writer tests succeeded on freshly cached files and fictional
  files uploaded directly to the remote. The precise cause is unconfirmed.
- Close the staged writer before replacement; verify staged and destination
  bytes; recheck source/archive before replacement. Never silently fall back
  to truncating the existing file in place.
- Before document/archive replacement, preserve local previous/intended copies.
  Failed saves also retain separate snapshots, keep in-memory tasks, and pause
  automatic refresh. This narrowly scoped data-loss recovery is necessary for
  this incident; deferred merge/conflict/version-control ideas remain deferred.
- Four new regressions cover false successful replacement with truncation,
  immutable failed-save recovery snapshots, successful completion recovery,
  closed staged handles and changes during staging. All 27 task/file tests
  and seven portable GUI tests pass, with strict Clippy for both frontends.
- Native GUI smoke passed. Ten actual native completion toggles on an isolated
  fictional rclone file passed with auto refresh enabled. The live source was
  only inspected for size; its contents were neither printed nor modified.
- Documented recovery, privacy, delayed-upload limits and unconfirmed cause in
  README/help and v0.1.1 release notes. Linux runtime remains unverified.

## First release milestone (2026-10-09)

- Marked the native Windows milestone as the regular v0.1.0 release, rather than
  claiming complete parity. Release notes describe actual features, local
  validation, deferred requests and remaining Windows/Linux gaps.
- Packaged the native Windows x86-64 executable with README, help, license,
  upstream asset attribution and release notes, plus a SHA-256 checksum file.
  No personal tasks, settings, screenshots or local profiles are included.
- GitHub-hosted CI remains unverified. Local Windows validation is recorded
  separately; no successful Linux run is claimed.

## Archive destination picker and deferred shortcut (2026-10-09)

- Recorded Ctrl+D first in BACKLOG, with a conflict recheck, displayed default
  shortcut, and retained Ctrl+Shift+C alias. No shortcut behavior was changed.
- Native Windows Options and manual archiving now select existing or new archive
  destinations without an overwrite confirmation. The picker title explains
  that tasks will be appended. New File retains its overwrite confirmation.
  Selecting a destination does not write to it; archive append logic is unchanged.
  The portable frontend's separate file picker is unchanged.
- Expanded the real Windows GUI smoke check to select a nonempty fictional
  archive, verify no confirmation blocks selection, check the Options path,
  and compare exact file bytes afterward. This and the full native smoke pass.
- Formatting, all 23 tests, strict Clippy, and the optimized Windows build pass.
  Updated executable: `target/parity/release/todotxt-rs.exe`; the running normal
  release was left open. Linux runtime was not tested.

## Mounted-drive loading fix (2026-10-09)

- Reproduced error 1005 on the maintainer's mounted file without displaying its
  contents or writing to it: direct Rust reading succeeds, while canonicalize
  fails on the mount's final-path query.
- Made canonicalization optional for document loading and archive destinations.
  Use an absolute path when the filesystem cannot resolve the final path; keep
  canonical/symlink resolution when supported. Actual read errors still fail.
- Retained byte-based external-change checks and atomic saves. Windows self-archive
  protection also recognizes case and extended-prefix variants when final-path
  resolution is unavailable. Archive IO uses its resolved absolute destination.
- Added four regressions for unsupported-volume loading, unchanged bytes/BOM/
  newlines, successful local save and refused external changes, archive fallback,
  missing files, and Windows self-archive across path representations.
- The updated Document loader successfully opened the actual mounted source and
  rechecked it as unchanged. Its path and task contents are not committed.
- All 23 native/library regression tests, format check, strict Clippy, optimized
  release build and native GUI smoke passed. The smoke script now recognizes a
  running app owning Ctrl+Alt+M on both launches, dismissing only the expected
  shortcut-conflict dialog. No deferred merging, conflict resolution or watcher
  feature was implemented. The updated release is in `target/parity/release`
  because the normal release executable is running and locked.

## Tray right-click and global shortcut verification (2026-10-09)

- Verified the existing release's notification-area Exit menu against an isolated
  fictional todo file; the reported missing menu was not reproduced in that build.
- Updated the notification icon to Windows version-4 callbacks, decoded packed
  event messages while retaining legacy support, and kept its standard tooltip.
  Restore callback version after Explorer restarts. Release application state
  before the context menu's nested message loop so notifications and commands
  remain available while the menu is open.
- Expanded native smoke coverage to inspect the actual Exit item and select it
  while the owner is hidden and minimize-on-close is enabled. File Exit and tray
  Exit are verified independently. Both passed against the rebuilt release.
- With the original application closed, Windows SendInput Ctrl+Alt+M chords
  successfully hid and restored the isolated application. This verifies actual
  OS shortcut delivery rather than only posted WM_HOTKEY messages.
- Keyboard injection is opt-in (`-PhysicalHotkey`) for interactive local checks;
  ordinary CI smoke runs retain message-based checks.
- Built and smoke-tested `target/release/todotxt-rs.exe`. Test fixtures, profiles
  and captures stay ignored and contain fictional data. No personal file changed.

## Accepted printing and donation scope (2026-10-09)

- Maintainer accepts the current printing solution as finished. Closed embedded
  print preview and exact upstream paper layout; do not pursue those differences.
- Donations are finished by intentional omission. Do not add donation UI.
- Inspected upstream UpdateChecker and its menu handler: optional startup
  version checking plus a website link, with no update download or installation.
  Corrected the parity notes and README to describe that distinction. The Rust
  port does not currently check application versions.
- Recorded these decisions in AGENTS.md so future work respects them. No
  application behavior changed. Earlier entries below describe historical scope.

## Remaining Windows parity work (2026-10-09)

- Added native tray icon/context Exit, double-click show/hide, minimize-on-close,
  and optional Ctrl+Alt+M registration. Tray setup failures retain an accessible
  window; hotkey conflicts show an error while retaining tray use. Handle Explorer
  restarts by recreating the icon and restoring the window if recovery fails.
- Added the native Windows font chooser and persisted family, weight, italic,
  underline, strikeout, size and color. Native GDI task/group rendering uses the
  chosen font; completion/due/link colors retain upstream behavior.
- Replaced the tabbed filter dialog with a scrolling Active + nine-preset form.
  Added priority/project/context suggestions in native and portable filter fields.
  Portable task suggestions now also accept Space. The portable Options dialog
  supports font effects/color and the debug-logging preference.
- Added opt-in action logging without task, draft, filter or path contents;
  existing error logging remains available and may include paths in errors.
- Matched the seven-day title-bar calendar toggle in both frontends and the
  Windows task-list Right Shift binding.
- Added a native Windows printer chooser, GDI date/details table output and
  separate Ctrl+Shift+P preview command. Shared HTML output now reproduces the
  original date/details columns, group headers and colored metadata, safely
  escaping task text. Embedded preview and exact paper layout still differ.
- Windows raw/project/context sorting uses user-locale NLS comparison, matching
  the original .NET Framework culture behavior. Linux ordering remains deterministic.
- Regression coverage includes backward-compatible settings, font/tray setting
  round trips, log content boundaries, printable dates/groups/escaping, portable
  Space completion, and the expanded native Windows smoke checks.
- Native smoke passed the original file-safety/resize flows plus scrolling filter
  suggestions, font/printer cancellation, saved preferences, tray minimize,
  callback restore, close-to-tray, hotkey-message restore, title-bar calendar and
  forced File Exit. Physical printing and physical hotkey delivery are not claimed.
- Final validation passed: format check; 19 task/file/settings/printing regression
  tests in an isolated Cargo target directory; seven portable GUI event tests;
  strict Clippy for native and optional portable builds; optimized native release
  build and expanded release smoke checks. The release is available at
  `target/parity/release/todotxt-rs.exe`; the ordinary output was locked by a
  running application, which was left in place.
- GitHub-hosted CI did not start; Linux build/runtime validation is still pending.
  No deferred backlog feature was implemented. Full parity is not claimed.

## Fresh repository preparation (2026-10-08)

- The owner deleted the previous GitHub repository after its old commit URLs
  continued to expose the removed sample. Prepared one parentless initial commit
  containing the cleaned project and fictional fixture.
- Reviewed all tracked files for known original task lines, likely credential
  strings, local user paths, screenshots and build/local artifacts. No matches
  were found. The icon matches the public upstream source.
- Use the owner's GitHub no-reply address for the new commit. Ignore the whole
  samples and screenshots directories, browser automation output, environment
  files and common private-key file types to reduce accidental publication.

## Personal sample removal (2026-10-08)

- Replaced the personal sample with a fictional demo fixture. Updated both
  frontends and the fixture regression test; no real tasks are bundled now.
- Removed personal screenshots and blocked the old sample path and screenshot
  PNG files in Git ignore rules. Working rules prohibit publishing real tasks.
- Purged the personal sample and screenshots from every published commit and
  force-pushed the cleaned master branch with an explicit lease. Removed local
  tool snapshot references and pruned the original sensitive Git objects.
- Verified all rewritten commits for removed paths, original task text, and
  private screenshot blobs. GitHub had no forks, PRs, releases, or uploaded build
  artifacts requiring separate cleanup. Local cleanup notes contain no task data.
- Fictional fixture validation passed: 22 tests, strict Clippy, release build,
  and native Windows smoke flows including reflow and external-change safety.
- Old clones must be replaced or cleaned; merging old history could reintroduce
  the removed data. GitHub caches are outside this rewrite and were not pursued.

## Resize regression and parity assessment (2026-10-08)

- Reproduced the reported native resize failure. Default Win32 processing
  synchronously sends WM_SIZE, but our handler retained the mutable application
  borrow and skipped that nested notification. Released state before calling
  DefWindowProc so width/height changes and maximizing relayout controls.
- Skip zero-size minimized layouts and compare the actual list client width
  before reflowing task text. Height-only changes retain the task viewport and
  update status layout. Wrapping remains controlled by its existing preference.
- Extended the native smoke check with width changes, measured wrapped-row
  heights, height changes, maximize, taskbar minimize, restore to the preceding
  maximized state, and restore to normal. It passes against the rebuilt release,
  alongside task/editor/dialog and external-change safety checks.
- Formatting, 16 default tests, strict Clippy, and release build passed.
- Added a parity status table. Ordinary taskbar minimization is verified;
  tray/minimize-on-close/global hotkey remain missing. Full parity and Linux
  runtime validation are still outstanding. No deferred feature was started.

## Deferred requests (2026-10-08)

- Recorded CLI operations, recurring tasks, OR filters, safe external-change
  reconciliation/history/conflict dialogs, prompt reload with cloud/rclone
  fallbacks, and an Android-first mobile companion in `BACKLOG.md`.
- Added the parity-first restriction to working rules and clarified that
  current filters only support AND. Documentation only; none implemented.

## Native Windows frontend (2026-10-08)

- Windows now defaults to a Win32 frontend. Real OS menus, EDIT, owner-drawn
  LISTBOX, native selection/scrollbars, status bar, file pickers, and separate
  owned dialogs replace egui controls. Styled task text uses GDI/Segoe UI.
- Added themed Common Controls v6, the upstream ICO in the executable, and
  per-monitor DPI awareness. Native window geometry uses `native-window.json`.
- Kept the Linux egui frontend and optional Windows `portable-ui` fallback.
  Windows default dependency tree excludes egui/eframe/rfd/arboard/glutin.
- Shared preference schema and existing task/file library preserve behavior.
  Added controller regressions for retained drafts after external changes,
  safe reload/retry, physical duplicate identity, and shared preferences.
- Fixed Win32 reentry during window destruction and routed queued keyboard
  events by their target control rather than later focus state.
- Passed 16 default tests and 22 tests with the portable frontend enabled;
  strict Clippy passed for both configurations. Formatting and release build
  passed on Windows. Linux runtime remains unverified.
- Release smoke check passed against real controls: Enter/save, completion,
  Enter in an owned task dialog, native Options, external-change error dialog,
  unchanged external bytes, retained draft, screenshot, and clean shutdown.
  CI now includes that native Windows smoke check.
- Release executable: `target/release/todotxt-rs.exe`, 2,838,016 bytes.
  Updated README/help/parity rules and `docs/screenshots/rust.png`.
- Upstream remains unmodified.

## Initial portable frontend

- Created project working rules and parity specification.
- Cloned upstream dev branch into reference/todotxt.net.
- Found the running Windows original (todotxt.exe).
- Inspected task parsing, file IO, menu/editor/list XAML, sorting and filters.
- Built the Rust Cargo package, standalone task/file/view library, and native
  egui desktop application. Windows Segoe UI regular/bold fonts and the upstream
  icon are used; Linux has system/embedded font fallbacks.
- Implemented task CRUD, multiselection/clipboard, completion, priority/date
  changes, archive, eight sorts, multi-tag grouping, filters/presets, editor
  suggestions, preferences, auto refresh, status counts, help and printable HTML.
- Added user-facing README and embedded help covering actual features, safe
  default demo copying, external-change refusal/recovery, archive partial
  failures, file preservation, settings locations, and known fidelity gaps.
- Added a Windows native preview/capture script and Windows/Linux CI checks.
- 19 tests passed on Windows (13 library/file/parity regressions and 6 GUI-event
  tests). GUI tests cover keyboard task flows, dialog focus, date entry,
  Ctrl-Enter, suggestions, preserved drafts and reload safety, and status paint.
- Final validation passed: `cargo fmt --check`, `cargo test --locked` (19 tests),
  `cargo clippy --locked --all-targets -- -D warnings`, and
  `cargo build --locked --release`.
- A GUI regression caught Enter surrendering editor focus in Ctrl-Enter mode;
  fixed it and verified plain Enter keeps the draft editable and Ctrl-Enter saves.
- Release executable built at `target/release/todotxt-rs.exe` (8,497,664 bytes).
  The isolated native preview script passed against this release build and
  captured `docs/screenshots/rust.png`; the preview closed cleanly afterward.
- Native window launch and visual capture verified. Native keyboard automation
  was unreliable in this host session; GUI-event tests are the keyboard evidence.
- No Linux distribution is available in the host's WSL installation. Linux CI
  configuration is present but has not been run or claimed as passed.
- Upstream checkout remains clean. The initial personal sample was later removed
  and replaced by fictional data; see the privacy cleanup entry above.

The first working port is ready for manual Windows/Linux use. Remaining parity
work is tracked in `PARITY.md` and the root README, particularly tray/global
hotkey behavior and exact widget/wrapping metrics. No full-parity or Linux-runtime
claim is made.

## 2026-10-10: shortcut delivery and rclone idle refresh

Removed the diagnostic-only v0.1.2-dev GitHub release and tag at the maintainer's
request. The supplied probe report passed all four save methods in both rounds
at all three read-back delays. This did not reproduce corruption; that
file-specific investigation is paused.

0.1.3-dev handles Windows system-key messages for Alt shortcuts, recognizes
numeric-keypad presets/sorts and forced Alt+F4 Exit, and fixes portable Alt+Left/Right priority removal.
Automatic refresh in both frontends checks metadata instead of repeatedly
opening/reading the task file. Rclone documents a write-back delay after last
use; its File.Size/ModTime cache queries do not open the cached item, unlike
content reads. Full byte checks before writes and recovery safeguards remain.
Tests cover metadata-only polling with content reads denied on Windows,
size/mtime change detection, baseline refresh after save/reload, and refusing
same-size/timestamp external content changes at save time. Windows smoke tests
include physical modifier chords through SendInput; Linux runtime is untested.

Validation: 32 task/file tests, eight portable GUI tests, formatting and strict
Clippy with default/portable features pass. Native release smoke checks pass
with Windows SendInput for modifier arrows, duplicate, sort keys, calendar,
reload, Options, tray hotkey and Alt+F4 with minimize-on-close enabled. The
original upstream Shift+9 priority-prefill shortcut remains an audited gap.

## Configurable direct writing for mounted files

The maintainer requested a save-method option after the source comparison:
upstream ToDoLib/TaskList.cs uses StreamWriter to truncate/rewrite directly,
whereas our tempfile persistence replaces by rename. The supplied rclone log
shows a cache-rename access-denied failure, followed by stale-cache removal.

0.1.4-dev adds Temporary file replacement (default) and Direct write (rclone
compatibility) in both Options dialogs, backed by the same serialized setting.
The latter checks the opened file before truncating, writes/syncs/closes and
verifies without creating or renaming a staged task/archive file. Both require
local previous/intended recovery copies before writes. New archives use exclusive
creation; no silent fallback or automatic retry is added. Direct writes can be
partial on interruption, with failed snapshots and previous in-memory tasks
retained. The setting applies immediately and survives reload/restart.

Regression tests cover file identity, byte formatting, local recovery, external
changes before truncation, archive creation/update, interrupted save recovery,
backup failure and settings lifecycle. Native UI smoke checks exercise Cancel,
selection persistence, actual direct completion saves, and restart.

Validation: 38 task/file tests plus eight portable GUI tests pass, as do
cargo fmt --check and strict all-target Clippy with default and portable-ui
features. Native release smoke passes, including save-method defaults, Cancel,
immediate direct completion through the existing file identity, persisted UI
selection after restart, and the prior file-safety/tray/dialog checks. Only
fictional fixtures were used; no affected-machine mount or Linux runtime was
tested. Native smoke handles the expected hotkey-owner warning without touching
the separately running user application.

## 2026-11-08: Windows self-archive CI failure

The f9ff3d6 Windows Actions job reproduced the existing self-archive test failure;
Linux was cancelled by matrix fail-fast. Reproduced locally with the unchanged
test by setting the child test process TEMP/TMP to a fictional directory's 8.3
alias. Archive fallback kept the short spelling while the document used its
canonical long path. Text comparison missed the same file, archive append
duplicated its contents, then source-change protection stopped removal.

0.1.5-dev resolves both existing paths where supported and compares available
file identities for other aliases, including hard links. Windows uses
attribute-only handles and 128-bit file IDs; Unix uses device/inode. Unsupported
mounted metadata remains optional. Added regressions for actual short paths and
hard links in both save modes; rejection must happen before backups or writes.
CI now lets both platform jobs finish independently instead of cancelling the
other platform on failure. The original regression remains enabled.

Local validation: all 40 task/file tests and eight portable GUI tests pass;
all 19 library tests also pass under a real Windows short-name TEMP/TMP alias.
Formatting, strict default/portable all-target Clippy, native release build and
native Windows smoke checks pass. Hosted Windows/Linux validation is checked
through the new Actions run; no local Linux desktop runtime claim is made.

Hosted validation of 7f4d209: Linux passed the complete workflow. Windows passed
all task/portable tests, both Clippy configurations and release build, then
reached a separate UI smoke failure selecting the archive path. Tightened the
filename-field locator to its ComboBox parent so hosted address/search edits
sharing ID 1001 are not selected. No storage assertion or test was disabled.

The quick ad hoc Filter... request is recorded in BACKLOG.md without implementation.
The hosted picker check still returned no path after the locator correction;
local PowerShell 5 and portable PowerShell 7 both passed. Updated automation to
wait for picker initialization and click its real Save button (BM_CLICK), rather
than posting a parent WM_COMMAND without a source-control handle. Local
PowerShell 7 native smoke passes with this route. Application code is unchanged.

Hardened the hosted UI assertion further: read control text through a typed C#
Win32 wrapper and compare the chosen file's identity, not its path spelling.
Failure diagnostics now read the actual current selection at failure time and
include the isolated fixture log. The previous diagnostic string was evaluated
before polling, so its empty "received" value was not reliable evidence that
selection was empty. PowerShell 7 local smoke passes; hosted verification follows.

Hosted diagnostics showed a valid but unchanged default Documents/done.txt
selection, not an empty result or storage failure. The script now identifies
the filename Edit by its known initial done.txt text, avoiding ambiguous IDs,
and sends character input after selecting its old text so the shell receives
normal edit/combobox notifications. It verifies entered text before clicking
Save, and retains the file-identity/content assertions afterward.

## 2026-11-08: project task list and planning requests

Made BACKLOG.md the source checklist for remaining parity/validation work and
future ideas. Preserved and included the maintainer's pending Promote dated
tasks entry. Recorded README reorganization and evaluating multiple task-file
support, explicitly requiring a usefulness/complexity assessment before design.
These ideas remain deferred; the README and application behavior are unchanged.

Added root todo.txt, generated one way by scripts/sync-backlog.py using only the
Python standard library. Each unchecked Markdown entry becomes one task with
+todotxt.rs, @parity or @deferred, and a source reference. Completed entries are
omitted. Full requirements are retained on single lines. AGENTS.md requires
regeneration with future backlog updates; CI rejects a stale generated list.

Validation: generation/check mode, continuation text, CRLF input, completed-item
omission, grouping and stale-output detection passed using temporary fictional
examples. The generated list contains 20 pending project items. Formatting,
40 task/file tests and strict all-target Clippy pass. This is planning and
maintenance tooling only; no requested future application feature was implemented.

## 2026-11-08: actionable project tasks

Reworded the project checklist as concise actions and split bundled work into
independently finishable tasks. Detailed requirements remain in BACKLOG.md.
The generator now exports only bold task titles with project/context tags,
without paragraph notes or repeated source metadata. Updated the maintenance
rules so future regeneration preserves the shorter style. No app features changed.

At the maintainer's request, assigned explicit todo.txt priorities in the source
checkboxes: A for file-safety/reliability validation, B for remaining parity,
C for practical improvements/optional features, and D for exploratory or larger
ideas. The generator preserves the priority prefix; deferred scope still applies.

Validation: generated 38 short actions, stably ordered by priority. Verified
priority prefixes, title-only export, CRLF input, omitted completed tasks and
rejection of malformed titles. Synchronization, formatting, 40 task/file tests
and strict all-target Clippy pass. All detailed constraints remain in Markdown.

## 2026-11-08: workspace housekeeping

Audited generated artifacts, active processes and reparse points before cleanup.
The workspace accumulated duplicate build trees, historical preview profiles,
old release bundles/probes, a downloaded PowerShell runtime, obsolete Git reset
clones/helpers and fetched diagnostic sources. Retain the current executable
at target/release/todotxt-rs.exe and the pristine upstream source; remove the
rebuildable and obsolete workspace artifacts. Real-app data/recovery outside the
workspace and the separately running application remain untouched.

Smoke profiles and screenshots now use unique system temporary directories.
Successful runs remove their own directory after the test process exits;
failures or -KeepArtifacts retain diagnostics and print the location. Direct
screenshot capture also defaults to temporary storage. Cleanup validates its
resolved directory and rejects reparse points. Added permanent housekeeping
rules to prevent repeated workspace artifact accumulation.

Validation before removing caches: backlog synchronization, formatting,
40 task/file tests and strict Clippy passed. A PowerShell 7 smoke run passed and
removed its temporary profile/screenshot. The maintainer found the visible test
windows disruptive during housekeeping; the working rules now exclude GUI
smoke from housekeeping/documentation-only tasks. No more GUI checks are run
for this cleanup. Settings-path checks confirmed the live task/archive are not
inside the disposable workspace folders; no task contents were inspected.

Cleanup result: removed approximately 7.72 GiB of generated file contents
(about 7.1 GiB of additional free disk space), including 320 redundant executable
copies. Deleted .local, browser logs, Python bytecode, obsolete preview/release
artifacts and all build outputs except the current release EXE. A small debug
cache remainder caused by concurrent file activity was rechecked and removed
without stopping the IDE. The workspace now has exactly one executable, whose
SHA-256 is unchanged. Upstream reference checkout and tracked source files are
intact. Build caches will be recreated normally when development next needs them.

## 2026-11-09: isolated project launcher

Added run-project.bat beside the retained release EXE, with a maintained copy in
scripts. It explicitly opens the repository todo.txt and supplies an independent
project config in local app data, so the normal app's settings/window state/logs
are not reused. The initial project profile disables tray/global-hotkey and
auto-archive, and enables priority sort, wrapping and automatic refresh. Existing
project settings are retained. The launcher resolves paths from its own location,
checks inputs, and supports --dry-run for validation without opening any GUI.

Validation: both launcher copies resolve the intended EXE, project todo.txt and
separate config through --dry-run; initial settings JSON parses and disables
tray/hotkey and auto-archive. Source/deployed copies match. No application was
launched, normal settings were not written, and build caches were not recreated.

## 2026-11-10: suggestions, priority creation and native date picker

Fixed the clipped Windows task suggestion dropdown: overlapping native siblings
now clip each other's painting, and both task/filter dropdowns use actual row
heights plus their border. Explicitly repaint the task popup when shown. An
isolated capture shows all four fictional project suggestions fully visible
before keyboard navigation.

Implemented upstream Shift+9 priority-prefilled task creation in both frontends.
Retain positive filter text after the opening prefix, put the caret after `(`,
and show priority suggestions. Editor-focused typing keeps its normal behavior.
The portable keyboard regression also checks filter preservation, caret position,
suggestion acceptance and that opening/accepting suggestions alone does not save.

Compared upstream SetDueDateDialog and replaced Windows due/threshold text
prompts with native date/time pickers and calendar dropdowns. T selects today;
Up/Down moves one day while the calendar is closed. Calendar navigation remains
native, Enter accepts and Escape cancels. Portable calendar selection is now an
explicit parity item; its existing date text entry remains available.

The maintainer considers the file save/refresh issue resolved for now. Recorded
that status while retaining further affected-mount safety/upload checks as
validation work. Deferred feature ideas remain deferred; regenerated todo.txt.

Validation: formatting, 41 native tests, 50 tests with portable-ui enabled, strict
Clippy in both configurations, backlog synchronization and whitespace checks
pass. The isolated Windows smoke run passes physical Shift+9, date/calendar
selection and shortcuts, full suggestion row sizing, and its existing native
file/dialog/tray/shortcut checks. Its first run exposed test-state interference:
a future threshold hid the fictional task before later completion checks. The
test now restores date/filter state between checks; the full rerun passes.
Linux desktop runtime remains unvalidated.

The optimized release build now succeeds and updates
target/release/todotxt-rs.exe after the maintainer closed the project instance.
No user application was stopped or launched for this rebuild.

## 2026-12-07: extension-format research

Reviewed the todo.txt format README, SwiftoDo syntax and recurrence pages, and
the todo.txt-cli dorecur documentation and examples. Recorded the base format,
`key:value` extension boundary, normal/strict recurrence, differences between
clients and open design questions in [FORMAT-EXTENSIONS.md](FORMAT-EXTENSIONS.md).
Linked the deferred recurrence tasks to those notes. No application behavior
changed; this is research for future work after parity.

## Portable date, font and sorting parity

The portable due and threshold dialogs offer a month grid, a Today button and
one-day changes with Up/Down in the text field. Date edits are saved when the
dialog is confirmed. The existing relative date entry is still available.
Portable Options now applies the installed font family and closest available
weight to task rows and uses bold faces for group headers. Preferences are
shared with the native Windows frontend. Linux uses system collation for
alphabetical, project and context comparisons, with ordinal fallback when the
configured locale cannot be loaded.

A Windows headless regression covers a leap-day transition and confirms that
arrow keys edit the draft until confirmation. The Linux desktop review is
still tracked in BACKLOG.md. This Windows host reports that WSL2 requires
virtualization support before it can run a distro.

## 2026-12-20

Both frontends now offer a startup update check. The option defaults off.
A background request checks the project's latest stable GitHub release
against the running version. Help links to its release page when a newer
version is available.

Linux/X11 tray mode uses StatusNotifierItem for hiding, restoring and exiting.
The window is restored if the tray service disappears. X11 sessions register
Ctrl+Alt+M and report shortcut conflicts. The window toolkit cannot hide and restore a native Wayland window through its
visibility API, so tray mode is limited to X11 windows. The backlog tracks
Wayland tray and global shortcuts alongside real desktop validation.

## Desktop smoke coverage

Linux CI now runs the app under an isolated X11 window manager and D-Bus
session. The smoke script exercises Ctrl+Alt+M, tray activation, close to
tray, watcher disconnect, re-registration and tray Exit.

The Windows smoke script removes the test window's notification icon,
sends TaskbarCreated to that window and checks that the shell registered
the replacement icon. This exercises the recovery handler. An actual
Explorer restart remains a separate desktop check. The isolated Windows smoke
passed locally. The first X11 run exposed a missing runtime library on the
runner, so the workflow now installs libxkbcommon-x11 before launching the app.
The corrected X11 smoke passed all tray and shortcut checks in CI. The hosted
Windows recovery smoke also passed.


## 2026-12-22

Compared task dialogs with the reference source. Both frontends now open
Set Priority with the selected letter or A and support Up/Down in the field.
Postpone and Threshold accept named days and ISO dates as well as a numeric
offset. Named threshold dates change only the threshold field and use one
document edit. A zero offset leaves the line alone.

The Windows release build, both test configurations, strict Clippy and the
isolated native dialog smoke test passed.

## 2026-12-25: Windows parity checkpoint

Built and tested v0.1.6-windows-parity. Native tests (43), tests with the
portable frontend enabled (53), formatting, strict Clippy in both
configurations, and the isolated Windows release smoke passed. The smoke
used physical shortcuts and Ctrl+Alt+M. Its first run timed out at the archive
picker. The full retry passed, including archive selection and tray recovery.

Compared the official todotxt.net portable 3.3.1.0 with the Rust build using
separate copies of the fictional fixture. Both saved a new task. Captures at
two widths showed the same task order and counts, with differences in spacing,
initial selection and hyperlink wrapping. PARITY.md records the scope of
the checkpoint and the outstanding desktop and storage checks.

## README and guides

Rewrote the README around the demo, opening a task file, and the current
Windows checkpoint. Detailed usage, file safety, and development steps now
live in focused guides. Closed the README backlog items and regenerated the
project todo.txt.

## License clarification

Documented BSD 2-Clause for the Rust port and preserved the original todotxt.net
license verbatim in LICENSE-UPSTREAM. The build guide records which notices to
include in release archives.

## Rust 1.101 CI repair

Rust 1.101 Clippy found production helpers after the portable GUI test module.
Moved the test module to the end of desktop.rs. The CI test and lint steps now
report a failed command's diagnostic in the job annotations.
