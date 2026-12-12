# rec — functional test report

- **Program under test:** `rec` (workspace at `D:\code\rec`), version 0.0.2
- **Build:** `cargo build --release` (HEAD `4dcde27`), binary `D:\code\rec\target\release\rec.exe`
- **Date:** 2026-12-12
- **Platform:** Windows, PowerShell 5.1, Rust 1.100.0
- **Test area:** `D:\code\rec-test`
- **Data dir:** `%APPDATA%\.rec` (restored to its pre-test state afterwards)

The current source was rebuilt before testing because the checked-in release binary
(11:41) was older than the sources (12:00, HEAD `4dcde27`).

## Summary

| Command | Result |
| --- | --- |
| `rec` (no args) | Prints help. No `--help`/`help`/`-h` support. |
| `rec init` / `i` | Works. Creates `rec.toml`, derives name from cwd, random 8-hex id. Re-init is detected. Wrong arg count handled. |
| `rec save` / `s` | Works. Full snapshot, nested dirs, hidden files, unicode names, binaries, empty files, 5 MB and 500 MB files, dedup. >2.1 GB files skipped and reported. |
| `rec list` / `ls` | Works for normal comments. Fails on mixed-width timestamps. **Panics on some UTF-8 comments.** |
| `rec load` / `ld` | **Critical bug: on Windows a load of any save created by the current version deletes the whole working directory.** Restoration itself (compression, nested dirs, binary/empty files, ignores, `rec.toml` protection) works when paths are in the older on-disk format. |
| `rec status` / `ss` | Stub, returns hardcoded `asd.txt +20/-40`. |
| `rec diff` / `d` | Actually implemented (README still calls it a stub). Works for normal relative/absolute paths; fails for `./file`, non-UTF-8 current files, paths not in the newest save, and ignores trailing-newline changes. |
| planned cmds | `branch`, `merge`, `login`, `push`, `sync` are dispatched as “Unknown command” and suggest themselves. |

## Critical issues

### 1. `rec load` wipes the working directory on Windows (data loss)

Reproduction (fresh project, current build):

```text
> rec init
> echo one > a.txt
> rec save "snapshot"          # save id e.g. 0ca9ae81
> rec load 0ca9ae81
Successfully restored save 0ca9ae81.
> dir /b                      # <empty> — a.txt, rec.toml and all dirs are gone
```

Root cause: `save_files` stores `normalize_path(absolute_path)`, which produces
`D:/code/project/a.txt`, while `delete_not_saved` compares that with
`entry.canonicalize()` directly, which on Windows returns
`\\?\D:\code\project\a.txt`. The strings never match, so every non-ignored file
(including `rec.toml`) and every empty directory is deleted after the restore.

- Introduced in commit `a11822a` (“save paths as normalized now”).
- Saves created by older versions (stored as `\\?\D:\...`) still load correctly.
- Suggested fix: run the existing `normalize_path()` on `existing_path` before
  comparing, or compare canonical forms on both sides.

### 2. `rec list` panics on a multibyte comment

Truncation uses byte slicing `&save.comment[..20]` (`rec-cli/src/main.rs:335`).
If byte 20 is inside a multi-byte UTF-8 character the process panics:

```text
> rec save "aaaaaaaaaaaaaaaaaaaéz"   # 19 ASCII + é (2 bytes) + z = 22 bytes
> rec list 2
thread 'main' panicked at rec-cli\src\main.rs:335:42:
end byte index 20 is not a char boundary; it is inside 'é' (bytes 19..21 ...)
[exit 101]
```

Use a char-aware truncation (`chars().take(20)`) instead.

## Behaviour / documentation mismatches

- **No undo save on load.** README says `rec load` first saves
  `<< Loaded save: <id> >>`. `load()` never calls `save()`; `rec list` count is
  unchanged after a load. Combined with issue 1, restores are not undoable.
- **`diff` is not a stub** (it works), while **`status` is a stub**. README marks
  both as stubs.
- **>2.1 GB files: skipped on save, deleted on load.** A skipped file is not in
  the save’s file list, so a load treats it as “not in save” and deletes it.
  Tested with a sparse 2.2 GB file: save reported
  `Couldn't save files over 2GB: huge.bin - 2200 MB`, then load removed it.
- **`*pattern*` ignores do not work.** Only one leading *or* trailing `*` is
  stripped. `*.log` and `Cargo*` work; `*secret*` matches nothing.
- **Any file named `rec.toml` is never restored**, not just the project root
  config. `sub/rec.toml` is saved but `load` skips it because the check uses the
  base name, so local edits to nested `rec.toml` files survive a restore.
- **`diff ./file` fails** (`Query returned no rows`) because `.` segments are not
  resolved before the DB lookup; `file`, `sub/file`, `sub\file` and absolute
  paths work. Lookup is case-sensitive on Windows.
- **Copy/move limitation is destructive.** Running `load` from a copied project
  writes files to the original absolute paths and deletes every file in the copy
  (including `rec.toml`). Documented as “absolute paths”, but worth a warning.
- **Timestamps are TEXT and sorted lexicographically.** Existing data with a
  9-digit timestamp (`333135740`) is listed as the *newest* save ahead of
  13-digit timestamps. `diff` picks “latest” the same way.

## Smaller observations

- All error paths exit with status **0** (only the panic returns 101), so scripts
  cannot detect failure. Examples: unknown command, missing save, invalid limit,
  failed restore.
- Planned commands are not wired: `rec branch`, `rec push` → “Unknown command”
  plus “Suggested existing commands: branch/push”; `rec log` suggests `login`.
  README says there is no `log` command, but the suggestion is confusing.
- `rec list +3`, `list 03`, and `list 4294967295` are accepted; overflow and `0`
  are rejected. `list 0` prints “Limit must be a positive number.”
- Empty save messages cannot be expressed on Windows via the usual shells
  (`rec save ""` becomes a missing argument).
- Argument command is trimmed (`"  list  "` works), but an all-whitespace
  command yields `Unknown command:` and suggests every command.
- Colors/ANSI escapes are forced even when stdout is redirected
  (`colored::control::set_override(true)`), so piped output contains escape codes.
- SQL is built by string interpolation: the `load` save-id is interpolated into
  the query and `project.id` into table names (SQL-injection surface, local only).
- No transactions around `save`; an error halfway through leaves orphan
  `hashes_*` rows and unreferenced blobs. The object store is never garbage
  collected.
- Symlink/junction cycles do not hang: save aborts with OS error 1921.
- Unicode paths, hidden files, spaces in names, empty files, binary content,
  CRLF content and compressed blobs round-trip byte-for-byte (verified with
  SHA-256 and BLAKE3-keyed objects) when the load path bug is worked around.
- Dedup works in-save, across saves and across projects (same content → one
  object, e.g. 22-byte file shared by `project4`/`project5`).
- Compression levels: 5 MB random file stored with ~127 bytes of zstd overhead;
  500 MB run stored as 15 KB and restored with matching SHA-256.
- `.rec` is created at `%APPDATA%\.rec`, marked hidden on Windows, with
  `db/data.sqlite` and content-addressed `data/<blake3>` objects; per-project
  `hashes_<id>` (with hash index) and `saves_<id>` tables are created on demand.
- Missing `rec.toml` prompts `y/N`; `n`/EOF aborts, `y` runs `init` and exits.
  A `rec.toml` without `id` gets `id = "…"` appended and parses on the next run.
  Invalid TOML prints `Parsing error: Invalid rec.toml file`.
- Missing DB file is recreated automatically (`No saves found…`, then saves work).
- Missing/corrupt blobs, read-only targets and file-vs-directory conflicts surface
  as error messages (exit 0) rather than panics.

## Test matrix (all executed)

- help: no args, `--help`, `-h`, `help`, unknown, partial (`a`, `log`), aliases
- init: fresh, repeat, extra args, unicode/space cwd, missing id, invalid toml
- save: normal, nested, hidden, unicode, spaces, empty, binary, CRLF, 5 MB,
  500 MB, 2.2 GB skip, dedup (within/across projects), empty cwd, branch, ignores
  (`target`, `*.log`, `Cargo*`, `*.md`, `*secret*`, `*`), wrong arg count
- list: normal, limit 0/negative/non-number/overflow/huge, empty project, long
  ASCII comment, unicode comments (short, boundary-safe, boundary-splitting),
  ordering, aliases
- load: success, nonexistent id, uppercase/prefix id, wrong args, older save,
  ignored files, `rec.toml` protection, nested/empty/binary/unicode files,
  files added after save, empty dirs, missing/corrupt blob, readonly target,
  file-dir conflict, zero-file save, copied project, current-format vs legacy
- status: normal, extra args, empty project
- diff: unchanged, add/remove/change, multi-hunk, empty file, trailing newline,
  untracked, missing, binary, file absent from newest save, `./path`, absolute,
  subdir, aliases
- storage: fresh DB, schema/indexes, dedup counts, compressed sizes, `.rec`
  hidden attribute, path normalization, timestamps, id format

Helper scripts used during testing are in `tools/` (`dbdump.js`, `query.js`,
`rewrite_paths.js`, `delete_save.js`, `run.js`). They are read-only except when a
test explicitly rewrote path columns in the throwaway project tables. The global
`%APPDATA%\.rec` store was restored to its pre-test contents afterwards.
