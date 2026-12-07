# todo.txt extensions: research notes

Researched 2026-12-07 for future work. This records how other applications
interpret plain-text tasks; it is **not** a description of features currently
implemented by todotxt.rs or a decision to implement them. See
[BACKLOG.md](BACKLOG.md) for the deferred recurrence and CLI work. The original
todotxt.net checkout remains the specification for parity work.

## The portable base

The [todo.txt format README](https://github.com/todotxt/todo.txt/blob/master/README.md)
defines one task per line. For incomplete tasks, an optional `(A)`–`(Z)` priority
comes first, followed by an optional `YYYY-MM-DD` creation date. Projects and
contexts can occur later anywhere in the line, can occur more than once, and
are case-sensitive. A completed task begins with lowercase `x `; its completion
date and creation date are both optional in the format. When both dates are
present, completion date precedes creation date. A date-less completed task is
valid under the format, although [SwiftoDo's completed-task page](https://swiftodoapp.com/todotxt-syntax/completed-tasks/)
only recognizes its stricter form with a completion date.

The base format permits extra metadata as `key:value` tokens with a nonempty,
space-free value. It does **not** assign behavior to `due:`, `t:` or `rec:`.
[SwiftoDo describes](https://swiftodoapp.com/todotxt-syntax/due-dates-and-threshold-dates/)
`due:YYYY-MM-DD` as a due date and `t:YYYY-MM-DD` as a threshold or start date
before which the task should be hidden/deferred. Both are already understood by
todotxt.net and todotxt.rs; `rec:` remains ordinary task text in todotxt.rs.
The [SwiftoDo syntax overview](https://swiftodoapp.com/todotxt-syntax/) links
its format, date, recurrence and completion explanations. Its more detailed
[overview](https://swiftodoapp.com/todotxt-syntax/syntax-overview/) also
emphasizes that the format has no standard task notes or attachments. These
pages document that app's behavior, not a universal extension standard.

## Recurrence conventions worth preserving

[SwiftoDo's recurrence guide](https://swiftodoapp.com/todotxt-syntax/recurrence/)
and the [todo.txt-cli `dorecur` add-on](https://github.com/owenh000/todo.txt-cli-dorecur)
both use `rec:` and create the next task **when an occurrence is completed**;
neither needs a timer to generate tasks while idle. The completed occurrence
remains a completed task. Their common units are `d` (calendar days), `b`
(weekdays, with no holiday calendar), `w` (weeks), `m` (months) and `y` (years).
For example, `rec:2w` repeats at a two-week interval. A leading plus in the
*value*, as in `rec:+1m`, means strict recurrence; it does not mark a project.

| Rule | Normal `rec:1w` | Strict `rec:+1w` |
| --- | --- | --- |
| Next due date | Completion date plus one week | Previous due date plus one week |
| Missed occurrence | Next date moves with actual completion | Next date stays on the original schedule; it may already be overdue |
| Typical use | Work repeated after doing it | Work due on fixed calendar dates |

SwiftoDo requires a unit letter in its described syntax and assumes today as
the old due date when none exists. It says the new occurrence gets an updated
creation date and that any threshold keeps its original day offset from the
due date. `dorecur` additionally accepts a bare number (days by default). Its
documented behavior with **neither `t:` nor `due:`** is to copy the task
without introducing a date. It removes the original creation-date prefix
before passing the new task through todo.txt-cli's `add` command; the eventual
creation-date policy therefore depends on that CLI's configuration. These are
real interoperability differences, not details settled by the base format.

For a task with both `t:` and `due:`, `dorecur` documents the following:

* Strict recurrence advances each date independently by the interval.
* Normal recurrence computes the new threshold from completion date plus the
  interval, then preserves the original **number of days** from threshold to
  due date. This is worth testing for month/year units, where advancing both
  dates independently can produce a different gap.
* Month addition clamps a day that does not exist in the target month to that
  month's last day. Repeated monthly clamping may drift toward the 28th.
  Business-day addition skips weekends but does not know public holidays.

The add-on [source and examples](https://github.com/owenh000/todo.txt-cli-dorecur/blob/main/dorecur.py)
reject duplicate `rec:`, `t:` or `due:` keys and malformed dates. It rejects
completion of an already completed task. Its implementation marks the old task
complete and then invokes `add` separately; that is useful for understanding
its behavior, but todotxt.rs should design a save that avoids leaving just one
half of the operation if the second write fails. The add-on is GPL-3.0; these
notes describe behavior and do not copy its code.

## Decisions for future design

Before enabling recurrence in todotxt.rs, settle and test these points using
fictional tasks:

1. Select the accepted `rec:` grammar, especially whether bare `rec:1` is
   allowed, whether zero/negative intervals are rejected, and how malformed or
   duplicate tags are handled without mangling raw task text.
2. Choose the date-less rule and creation-date policy explicitly, including
   what happens with only `t:` and no `due:`. Preserve projects, contexts,
   priorities, tag positions and user text in the copied occurrence.
3. Specify normal and strict progression after late completion; decide whether
   strict recurrence creates exactly one potentially overdue occurrence or
   catches up to the next future date. Define month-end and leap-day behavior.
4. Make completion plus new occurrence a recoverable file operation. Keep the
   current external-change checks, mounted-file protections and archive behavior;
   prevent duplicate next occurrences on retry, reload or repeated completion.
5. Apply the same rules through GUI and any future CLI/mobile clients so that
   different frontends do not create divergent task histories.

Other ideas from these pages: retain strict plain-text portability as a design
constraint; treat `key:value` fields not known to this app as user text; avoid
assuming one client recognizes every valid completed line; and keep `done.txt`
as an archive of completed occurrences. SwiftoDo [describes its archive](https://swiftodoapp.com/todo-txt-file-setup/done-txt-file-options/)
as a file for completed tasks rather than an editable task list. None of these
observations changes the current app's behavior.
