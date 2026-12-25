# File safety and recovery

Edits save immediately. Use UTF-8, with or without a UTF-8 BOM. The app preserves
existing LF or CRLF line endings, final-newline presence, blank lines, untouched
whitespace, tag placement, and task order. Duplicate lines can be edited
independently. The editor trims surrounding whitespace by default. Options
can preserve it and can hide blank lines while keeping them in the file.

## When another program edits the file

Before saving, the app compares the current bytes to the version it loaded.
If they differ, it shows and logs an error, leaves the disk file alone, and
keeps your draft.

1. Copy any draft text you want to keep and dismiss the error.
2. Press F5 or choose **File > Reload File**.
3. Reselect the task and reapply the edit. Reload clears the old edit target.
   Saving retained editor text at that point creates a new task.

Save checks reduce the chance of overwriting an outside edit. Other editors
and sync tools can still write between the final check and the write. Keep
normal backups when sharing a file. Reconciliation is manual.

## Automatic refresh

Enable automatic refresh in Options. It starts off. With an empty editor
and no open dialog, the app checks file size and modification time about
once a second. It reads the contents only when those details change. This
avoids repeated idle opens that can defer cached uploads on rclone mounts.
See [rclone's VFS cache documentation](https://rclone.org/commands/rclone_mount/#vfs-file-caching).

Same-size edits with identical modification times and cached mount metadata
can require a manual reload. If opening a file can't read its metadata,
automatic refresh stays unavailable until a successful reload or save obtains
it. Save-time checks always compare file contents.

## Choose a save method

Use **Options > Save method**. The choice applies immediately to task and archive
files and is remembered across reloads and restarts in both frontends.

| Method | Behavior |
| --- | --- |
| Temporary file replacement (default) | Writes, syncs, closes, and verifies a temporary file beside the destination. Rechecks the source, replaces it, and verifies the result. |
| Direct write (rclone compatibility) | Opens the destination in place, checks its contents through the open handle, then truncates, writes, syncs, closes, and verifies it. An interruption can leave a partial or empty file. |

Both methods require local recovery copies before modifying task or archive files
and stop if those copies cannot be made. A failed replacement leaves the selected
method in place. Settings and recovery files always use temporary file replacement.
Saving preserves Unix permission bits or the Windows read-only flag where
applicable. Temporary replacement can lose filesystem-specific ACLs or attributes.

Mounted filesystems can delay uploads or fail to retain a write. Read-back verifies
the mounted view. Check eventual cloud contents separately and keep independent
backups. See [mount validation status](PARITY.md) and
[the diagnostic procedure](STORAGE-DIAGNOSTICS.md).

## Recover after a save or reload error

The recovery directory is local to your machine.

| Platform | Recovery directory |
| --- | --- |
| Windows | `%LOCALAPPDATA%\todotxt.rs\data\recovery` |
| Linux | `${XDG_DATA_HOME:-~/.local/share}/todotxt.rs/recovery` |

Each file has a recovery folder with `previous.txt` (before the save) and
`intended.txt` (the attempted save). These are refreshed before each write.
Failed writes also retain separate `failed-*` snapshots. Keep recovery copies
private. They contain task data and failed snapshots stay until removed.

If verification fails, the app retains the previous task list, pauses
automatic refresh, and shows the recovery path. Check the disk file, restore
the appropriate copy if needed, then explicitly reload. The app waits for
you to resolve the disk contents before resuming refresh.

If reload returns an unexpectedly empty or whitespace-only file after tasks
were loaded, the app keeps the task list and saves the last verified bytes
as `last-verified.txt` in an `empty-read-*` folder. This applies to automatic
and manual reloads. Check or restore the disk file before reloading. To
deliberately open an empty file, use **File > Open**.

## Archive and create files

Selecting a Windows archive path in Options only sets the destination.
Automatic path selection uses `done.txt` beside the task file. The archive
must be a different file. The app checks path aliases and available file IDs,
including Windows short names and hard links.

Archiving first appends completed tasks to the archive, then removes them from
the source. A new archive is created exclusively. If the archive write fails,
the source is left alone. If source removal fails after a successful archive
write, the app reports that both files contain the completed tasks. Resolve the
duplicates before trying again.

Choosing an existing path in **File > New** opens that file with its contents
intact.
