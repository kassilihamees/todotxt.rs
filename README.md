# <img src="assets/todotxt.png" width="32" alt=""> todotxt.rs

**Your to-do list is a text file. Give it a window.**

todotxt.rs is a keyboard-driven desktop app for [todo.txt](https://github.com/todotxt/todo.txt).
It brings the compact layout of [todotxt.net](https://github.com/benrhughes/todotxt.net)
to Rust, with native Windows controls and a portable Linux interface. There's
a menu bar, a one-line editor, and your list. The familiar shortcuts came along too.

```text
(A) Book a rehearsal room +JazzNight @phone
Send the set list +JazzNight @email
x 2026-04-04 Find the missing tambourine +JazzNight
```

Open that file in any text editor and it still reads like a list. Open it in
todotxt.rs and you can group by project, see what's due, and cross off the rehearsal room
with a keystroke.

## Try it

From a checkout, run this with stable Rust. The [build guide](docs/BUILD.md) lists
the Windows and Linux prerequisites.

```sh
cargo run --locked -- --demo
```

The demo is a writable copy of fictional tasks. To switch to your own list, use
**File > Open**. Press **N** to add a task, **Enter** to save it, **X** to toggle
completion, and **?** for the rest of the shortcuts.

## Make the list work for you

- **Stay on the keyboard.** Type `+` or `@` to reuse a project or context.
  Select a task and press **S** to set a due date or **Alt+Up** to raise its priority.
- **See just what you need.** Group tasks by project or context, hide tasks
  until their threshold date, or save a filter for the work you want to see today.
  Sorting changes the view and preserves the order in your file.
- **Keep the old stuff handy.** Archive completed tasks to a separate file such
  as `done.txt`, or print the current view.

## A note on saving

Edits save immediately. If another program has changed the file since it was
loaded, todotxt.rs refuses the write and keeps your draft. Saves are verified
and the app keeps local recovery copies. If you use an rclone mount, see the
[save methods and recovery guide](docs/FILE-SAFETY.md).

## Project status

The [v0.1.6-windows-parity checkpoint](https://github.com/kassilihamees/todotxt.rs/tree/v0.1.6-windows-parity)
marks verified Windows workflows. Linux desktop validation is still pending.
Older Windows ZIPs are prereleases with mounted-file warnings and predate the
current save safeguards. See the [parity notes](docs/PARITY.md) for what's been
tested and what's still open.

## More

- [User guide](docs/USER-GUIDE.md) for shortcuts, filters, and settings
- [Build and development](docs/BUILD.md) for setup and testing
- [Project backlog](docs/BACKLOG.md) for current work and future ideas

## License

The Rust port is licensed under [BSD 2-Clause](LICENSE). You can use, modify,
and redistribute it, including commercially, subject to the license's notice
requirements. The original code and icon from Ben Hughes's todotxt.net retain
their [upstream BSD notice](LICENSE-UPSTREAM).
