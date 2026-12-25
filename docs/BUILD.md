# Build and development

## Prerequisites

Install [stable Rust](https://www.rust-lang.org/tools/install).

- **Windows:** Use the MSVC Rust toolchain and Visual Studio Build Tools with
  the C++ workload. The default frontend uses Win32 controls and GDI. It runs
  without .NET or OpenGL.
- **Linux:** Use a graphical session with OpenGL. The portable frontend uses
  egui. On Debian or Ubuntu, install the following build and runtime libraries.

```sh
sudo apt install build-essential pkg-config libx11-dev libxkbcommon-dev libxkbcommon-x11-0 libwayland-dev libgl1-mesa-dev
```

If Linux file dialogs do not open, install `xdg-desktop-portal` and the portal
backend for your desktop.

## Build and run

```sh
cargo run --locked -- --demo
cargo build --locked --release
```

Run `target/release/todotxt-rs.exe` on Windows or
`target/release/todotxt-rs` on Linux. For the Windows checkpoint, check out
`v0.1.6-windows-parity` before building. Project versions are independent of
the original todotxt.net version.

On Windows, the optional `portable-ui` feature includes the portable frontend
dependencies. Pass `--portable-ui` to select that frontend at launch.

```sh
cargo run --locked --features portable-ui -- --portable-ui
```

## Distribution

Include both [LICENSE](../LICENSE) and [LICENSE-UPSTREAM](../LICENSE-UPSTREAM)
with source distributions and binary archives. Bundled third-party
dependencies remain subject to their own license terms.

## Verification

```sh
cargo fmt --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
python scripts/sync-backlog.py --check
```

On Windows, repeat test and Clippy with `--features portable-ui` to cover the
optional frontend. Library and GUI event tests cover parsing, edits, sorting,
filtering, drafts, archiving, and save safeguards. CI runs both Windows
configurations and a virtual X11 smoke test. See the [workflow](../.github/workflows/ci.yml)
and [desktop verification status](PARITY.md).

Use the Windows smoke script on an interactive desktop for native dialogs,
keyboard commands, tray behavior, resizing, and file safety. It launches
isolated test windows using a fictional fixture. Close unrelated dialogs
before running with physical input and leave the keyboard alone until it
finishes. Add `-KeepArtifacts` to retain the test profile and captures.

```powershell
./scripts/smoke-windows.ps1 -Binary target/release/todotxt-rs.exe -PhysicalShortcuts -PhysicalHotkey
```

## Project layout

| Location | Purpose |
| --- | --- |
| `src/task.rs`, `src/view.rs`, `src/document.rs` | Toolkit-independent library |
| `src/windows/`, `src/desktop.rs`, `src/main.rs` | Win32 UI, portable UI, launcher |
| `src/model.rs`, `src/settings.rs` | Windows controller and shared preferences |
| `tests/model.rs` | Draft recovery, duplicate identity, shared settings |
| `tests/parity.rs` | Upstream-derived regression cases and file tests |
| `fixtures/demo.todo` | Fictional demo data safe to distribute |
| `reference/todotxt.net` | Unmodified upstream checkout, ignored by root Git |
| `AGENTS.md` | Instructions for future work |
| `docs/HELP.md` | Help embedded in the application |
| `docs/PARITY.md`, `docs/PROGRESS.md` | Specification, gaps, verification status |
| `docs/BACKLOG.md` | Future ideas deferred until original-app parity |
| `docs/screenshots` | Host-window visual references |

To restore the reference checkout in a fresh clone:

```sh
git clone https://github.com/benrhughes/todotxt.net.git reference/todotxt.net
git -C reference/todotxt.net checkout c69f334bf6bdbf406f23199172b3b368892b6bae
```
