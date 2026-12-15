# Full re-test report — rec HEAD f91eadb

- Date: 2026-12-15
- HEAD: `f91eadb` — cleanup: scen 3 done; save: error handling + cleanup on save
- Binary rebuilt: `D:\code\rec\target\release\rec.exe`
- Platform: Windows, PowerShell 5.1
- App data backed up/restored: `%APPDATA%\.rec`

## Critical

- [x] **Fresh-project save fails.** After `rec init` in a completely fresh project, `rec save` fails with `The system cannot find the path specified. (os error 3)`. Cause: `save()` calls `clean()` before `save_files()` creates `%APPDATA%\.rec\data\<project-id>`. Pre-create the blob dir or make `clean()` handle missing/nonexistent project blob dirs as empty.
- [ ] **Junction loop crashes with stack overflow.** `rec save` on a project containing a junction back to itself printed `thread 'main' ... has overflowed its stack` instead of rejecting or skipping the cycle. It should reject symlinks/junctions or use cycle detection and a nonzero error.
- [ ] **Load can perform partial restores before failing.** Loading a snapshot while a saved file is missing produced `os error 2`, restored `a.txt` first, left `extra.txt` behind, and did not create the expected undo save. Root cause is `project.ignores(file_path)?` calling `normalize_path()` with `canonicalize()` on every saved path, so every missing or unreadable path aborts traversal.
- [ ] **Load is unsafe against readonly files.** Loading into a read-only file returns `Access is denied. (os error 5)`, leaves the target unchanged, and CLI exits 0. A readonly restore should use an atomic temp file or clear read-only with permission fallback, then restore file mode.
- [ ] **Directory/file conflicts are unsafe.** Saved file vs local directory and local file vs saved directory both return access-denied errors and can leave mixed state. `load` should detect conflicts before writing and either report and abort atomically or intentionally replace with a clear `--force` model.
- [ ] **Copied/moved project load writes into the original absolute path.** A project copied to another directory with the same `rec.toml` id can delete the target file and restore the source absolute path, leaving the target unchanged. Snapshot paths must be project-relative and/or move/copy should rebind project IDs.
- [ ] **Load can leave partial state with no transaction.** Files are written sequentially, extra files are deleted later, and the undo save is created afterward. Failure midway leaves a mixed snapshot and no rollback.

## High

- [ ] **Undo save is still post-load, not pre-load.** `<< Loaded save: id >>` hashes equal the restored target, not the pre-load state. Move pre-load snapshot creation before restoration or document that this is only a marker.
- [ ] **No save transaction on disk/database.** Hash blobs, hash rows, and save row are committed separately. Interrupted save may create orphan blobs/rows or a save with no row. `clean()` cleans this up but cannot restore or rollback partially failed saves.
- [ ] **Corrupt blob + `diff` false negative.** If current content hash matches saved hash but the blob is corrupted, `diff` immediately returns `No changes.` and never reads the blob. `diff` should validate saved blob existence/decompression before using the hash shortcut.
- [ ] **Corrupt blob load exits 0.** Zstd “Src size is incorrect” is printed, but `rec load` returns success-style exit code 0 and no undo save cleanup occurs.
- [ ] **No symlink/junction policy.** Junction loop crashes. External symlinks may escape the project during save/load/status/diff. `get_directory()` follows canonicalized paths and may operate outside the project.
- [ ] **GC per project can break shared blob assumptions.** Blobs are project-foldered now, but `clean()` assumes project-local hashes and removes by project directory. Cross-project dedup is no longer meaningful. GC should enumerate project-local references and never remove a blob until no save references it.
- [ ] **GC is not run atomically with save.** `save()` calls `clean()` before new blob writes, then saves and writes; concurrent saves could race deletion.
- [ ] **GC silently returns success after removing corrupt/unreferenced blobs.** `clean()` does not report counts or bytes reclaimed and cannot distinguish a manually corrupted referenced blob from a missing blob.

## Medium

- [ ] **All CLI errors exit 0.** Unknown command, missing save, missing file, bad limit, invalid id, readonly/load conflicts, corrupt blob, bad glob, and clean failures stay exit 0.
- [ ] **Status works but binary line counts are simplistic.** It reports `+1/-0` and generic binary differences rather than byte-level/diff metadata.
- [ ] **Save duplicate check prevents only exact no-change saves.** `status()` is called before save, but status/diff failures can return “No files changed” ambiguously or abort the save.
- [ ] **Ignore/restore behavior for missing paths is inconsistent.** Missing ignored/snapshot paths trigger canonicalize failures instead of being skipped or restored correctly.
- [ ] **Large-file threshold can leave blobs partially committed.** A 2.2 GB sparse file is skipped and load preserves it, but if it was previously saved in older versions it could be deleted or not restored consistently.
- [ ] **SQL is table-name/save-id interpolated.** Save IDs are validated in load for CLI, but `load()` itself accepts arbitrary save_id and interpolates it into SQL; project IDs are also interpolated. Use parameterized queries where possible and validate project IDs centrally.
- [ ] **No database locking test.** Concurrent `rec save/list/load/clean` processes can race table writes, blob writes, and GC; no lock protocol was added.
- [ ] **Root `rec.toml` and ignored files.** Root config is always saved and restored, while ignore rules should not let a local config hide project identity. Nested `rec.toml` is saved/restored where not ignored.

## Low / UX

- [ ] **Timestamp fixed-width display can overflow branch column** for long branch names. Branch column is only visual width 6; long branches push comment right but do not truncate. It should have a fixed format or dynamic header widths.
- [ ] **Unknown/planned commands stay unknown.** `merge`, `log`, `login`, `push`, `sync`, `clone`, `branch` have no implementation. `help`/`h`/`--help` work.
- [ ] **Wrong argument counts for load/clean/some commands print misleading text.** `clean_command()` says `Wrong number ... rec load` instead of `rec clean`.
- [ ] **Comment truncation and Unicode.** A 19 ASCII + `é` comment tests fine, fixed-width display no panic. Exact comment length threshold is still character vs byte mixed (`save.comment.len()` checks bytes while `chars().take` prints chars).
- [ ] **Invalid glob exits 0.** Glob parse errors are clear but should be nonzero.

## Verified working

- `init`, save, list, status, diff, load aliases and argument dispatch.
- Integer Unix-ms timestamps and newest-save ordering.
- RFC3339 UTC timestamp formatting in `rec ls/list`.
- UTF-8 save comments no longer panic.
- Binary diff reports “Binary file changed.”
- 2.2 GB sparse file: save reports skip and load preserves existing file; not written into snapshot.
- UNC path save/load: stored `//localhost/D$/...` and restored successfully.
- `clean()` Scenario 1: hash row for nonexistent save is removed.
- `clean()` Scenario 2: hash row with missing blob is removed.
- `clean()` Scenario 3: orphan blob is removed.
- Corrupt referenced blob: `clean()` still leaves/removes by reference but no validation of zstd contents.
- Root/nested files and Unicode names save/restore in ordinary cases.
- Exit 0 for all tested CLI failures (not a success).

## TODO order — recommended

1. Fix fresh-project save by making `clean()` handle nonexistent project blob dir or moving `clean()` after blob-dir creation.
2. Add load preflight: canonicalize parent paths without canonicalizing missing targets; validate every blob and zstd size before changing any working-tree file.
3. Implement atomic load: validate, restore to temp files, then rename; detect file/dir conflicts first; preserve readonly mode and permissions; rollback on failure.
4. Change undo-save semantics to snapshot pre-load state before writes, or remove undo save until it is implemented correctly.
5. Fix copy/move project behavior with project-relative stored paths, or rebind project ID before load in copied projects.
6. Reject junction/symlink loops and escape-to-outside paths; use `canonicalize` + relative containment checks.
7. Add nonzero exit codes for every error path and a consistent `anyhow`/CLI error result.
8. Make save transactional: database transaction around hash/save rows, and staged blob writes with cleanup of only blobs created by that save.
9. Make corrupt blob detection explicit in `diff`/load; validate zstd decompression and size.
10. Add GC locking/concurrency protection and output counts/bytes; run `clean` only after save/history operations succeed.
11. Add GC tests for concurrent writes, orphan rows, missing blobs, corrupt referenced blobs, and cross-project shared blobs.
12. Remove or fix the timestamp branch-width issue for very long branch names.
13. Replace save/load SQL formatting with parameter binding and centralized hex ID/project ID validation.
14. Fix clean/help argument text and implement or clearly mark planned commands.
