# todotxt.rs

A keyboard-driven desktop app for plain-text [todo.txt](https://github.com/todotxt/todo.txt) files.
It's a Rust port of [todotxt.net](https://github.com/benrhughes/todotxt.net)
with a native Windows interface and a portable Linux interface.

## Get started

Build the [Windows parity checkpoint](https://github.com/kassilihamees/todotxt.rs/tree/v0.1.6-windows-parity)
or the current source with stable Rust. See the [build guide](docs/BUILD.md) for
Windows and Linux prerequisites. Linux desktop validation is still pending.
Older Windows ZIPs on GitHub are prereleases
with mounted-file warnings and predate the current save safeguards.

```sh
cargo run --locked -- --demo
```

The demo is a writable copy of fictional tasks. To use your own file, choose
**File > Open**. Press **N** to add a task, **Enter** to save, **X** to toggle
completion, or **?** for shortcuts. Use the Sort and Filter menus to change
what you see.

Edits save immediately. If another program has changed the file, todotxt.rs
refuses the write and keeps your draft. See [file safety and recovery](docs/FILE-SAFETY.md)
before working with cloud or rclone mounts.

## Documentation

- [User guide](docs/USER-GUIDE.md) for shortcuts, filters, settings, and printing
- [Build and development](docs/BUILD.md) for prerequisites, test commands, and source layout
- [Parity and known gaps](docs/PARITY.md) for Windows verification and remaining Linux desktop checks
- [Project backlog](docs/BACKLOG.md) for planned work and future ideas

[BSD-2-Clause license](LICENSE). The port retains Ben Hughes's upstream
copyright notice and reuses the todotxt.net icon.
