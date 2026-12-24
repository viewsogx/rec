# Full re-test report — rec HEAD f91eadb

- Date: 2026-12-15
- Verification update: 2026-12-22 against HEAD `c876211`

## Verification status against HEAD c876211

- [x] **Fresh-project save fixed.** `rec init` followed by `rec save` now succeeds.
- [x] **Missing saved-file load fixed.** A deleted saved file is recreated and extra untracked files are deleted.
- [x] **Readonly load fixed for preflight.** Loading now aborts with `Fatal error: Read-only file can't be restored` instead of silently continuing.
- [x] **Self-junction loop fixed.** A junction pointing back to the project no longer crashes or recurses; it is skipped during save.
- [x] **Copied-project load fixed in relative-path test.** The target directory received `copied.txt` content from the source snapshot, rather than writing only to the original absolute path.
- [x] **Orphan GC passes.** `rec clean/gc` removed orphan hash rows and orphan blobs.
- [ ] **Diff plain-path mismatch remains.** `rec diff a.txt` returned `Query returned no rows`, while `rec diff ./a.txt` showed the actual diff. Absolute paths also failed. This is a stored `./file` vs input `file` normalization mismatch.
- [ ] **Corrupt blob false-negative remains.** `rec diff ./a.txt` reported `No changes` before reading a corrupt blob; `rec load` printed `Src size is incorrect` and exited 0.
- [ ] **Large files are omitted from snapshots and cannot be restored.** A file over 2.1 GB is skipped and is not represented by a hash row. An existing copy is preserved by `delete_not_saved` (which skips >2.1 GB files), but a missing large file cannot be reconstructed by load.
- [ ] **External symlink/junction containment is unverified and unsafe-looking.** The external-junction test caused `rec save` to hang/scan too long. Stop/skip external junctions based on canonicalized containment before traversing.
- [ ] **All CLI errors do not exit nonzero.** Bad load id and readonly/diff/load failures still returned exit 0. `merge` now panics with exit 101 instead of returning a planned-command error.
- [ ] **Oversized-file behavior remains incomplete.** The save limit omits large files from snapshot rows, and load preserves an existing >2.1 GB file but cannot restore a missing one. Provide explicit skipped-file metadata and a clear warning.
- [ ] **Directory/file conflicts remain.** Saved file vs directory conflict returns access denied and leaves exit 0; no preflight conflict validation or rollback.
- [ ] **Several commands panic with TODO-style implementations.** `branch`, `merge`, `sync`, `release`, and `update` exited 101 via panics; `login` and `clone` remain incomplete/specialized, and `push` is currently no-op/unknown depending dispatcher.


## Critical

- [x] **Fresh-project save fails.** After `rec init` in a completely fresh project, `rec save` fails with `The system cannot find the path specified. (os error 3)`. Cause: `save()` calls `clean()` before `save_files()` creates `%APPDATA%\.rec\data\<project-id>`. Pre-create the blob dir or make `clean()` handle missing/nonexistent project blob dirs as empty.
- [x] **Self-junction loop no longer crashes.** The project-junction test saved successfully; symlinks are skipped by `save_files`. External/outside containment still needs verification.
- [x] **Load can perform partial restores before failing.** Loading a snapshot while a saved file is missing produced `os error 2`, restored `a.txt` first, left `extra.txt` behind, and did not create the expected undo save. Root cause is `project.ignores(file_path)?` calling `normalize_path()` with `canonicalize()` on every saved path, so every missing or unreadable path aborts traversal.
- [x] **Readonly load has explicit preflight.** Loading now aborts with `Fatal error: Read-only file can't be restored` before writing. The CLI still reports exit 0, so this item remains only partially fixed.
- [x] **Relative copy/move behavior verified.** The copied-project test restored `copied.txt` into the target directory; no original-source write was observed.

## High

- [x] **Load can leave partial state with no transaction.** Files are written sequentially, extra files are deleted later, and the undo save is created afterward. Failure midway leaves a mixed snapshot and no rollback.
- [x] **No save transaction on disk/database.** Hash blobs, hash rows, and save row are committed separately. Interrupted save may create orphan blobs/rows or a save with no row. `clean()` cleans this up but cannot restore or rollback partially failed saves.
- [ ] **Corrupt blob + `diff` false negative.** If current content hash matches saved hash but the blob is corrupted, `diff` immediately returns `No changes.` and never reads the blob. `diff` should validate saved blob existence/decompression before using the hash shortcut.
- [ ] **Corrupt blob load exits 0.** Zstd “Src size is incorrect” is printed, but `rec load` returns success-style exit code 0 and no undo save cleanup occurs.
- [ ] **GC is not run atomically with save.** `save()` calls `clean()` before new blob writes, then saves and writes; concurrent saves could race deletion.
- [ ] **GC silently returns success after removing corrupt/unreferenced blobs.** `clean()` does not report counts or bytes reclaimed and cannot distinguish a manually corrupted referenced blob from a missing blob.

## Medium

- [ ] **All CLI errors exit 0.** Unknown command, missing save, missing file, bad limit, invalid id, readonly/load conflicts, corrupt blob, bad glob, and clean failures stay exit 0.
- [ ] **Status works but binary line counts are simplistic.** It reports `+1/-0` and generic binary differences rather than byte-level/diff metadata.
- [ ] **Save duplicate check prevents only exact no-change saves.** `status()` is called before save, but status/diff failures can return “No files changed” ambiguously or abort the save.
- [ ] **Ignore/restore behavior for missing paths is inconsistent.** Missing ignored/snapshot paths trigger canonicalize failures instead of being skipped or restored correctly.
- [ ] **Large-file threshold omits data.** A 2.2 GB sparse file is not hashed or stored. Load preserves an existing copy but cannot restore one that is missing.
- [ ] **SQL is table-name/save-id interpolated.** Save IDs are validated in load for CLI, but `load()` itself accepts arbitrary save_id and interpolates it into SQL; project IDs are also interpolated. Use parameterized queries where possible and validate project IDs centrally.
- [ ] **No database locking test.** Concurrent `rec save/list/load/clean` processes can race table writes, blob writes, and GC; no lock protocol was added.
- [ ] **Root `rec.toml` and ignored files.** Root config is always saved and restored, while ignore rules should not let a local config hide project identity. Nested `rec.toml` is saved/restored where not ignored.
- [ ] **Directory/file conflicts are unsafe.** Saved file vs local directory and local file vs saved directory both return access-denied errors and can leave mixed state. `load` should detect conflicts before writing and either report and abort atomically or intentionally replace with a clear `--force` model.

## Low / UX

- [x] **Timestamp fixed-width display can overflow branch column** for long branch names. Branch column is only visual width 6; long branches push comment right but do not truncate. It should have a fixed format or dynamic header widths.
- [ ] **Unknown/planned commands stay unknown.** `merge`, `log`, `login`, `push`, `sync`, `clone`, `branch` have no implementation. `help`/`h`/`--help` work.
- [ ] **Wrong argument counts should be checked.** Verify `clean_command` and other command modules print their own command name and required argument count; do not assume this is wrong until each module is inspected.
- [ ] **Comment truncation and Unicode.** A 19 ASCII + `é` comment tests fine, fixed-width display no panic. Exact comment length threshold is still character vs byte mixed (`save.comment.len()` checks bytes while `chars().take` prints chars).
- [ ] **Invalid glob exits 0.** Glob parse errors are clear but should be nonzero.

## Verified working

- `init`, save, list, status, diff, load aliases and argument dispatch.
- Integer Unix-ms timestamps and newest-save ordering.
- RFC3339 UTC timestamp formatting in `rec ls/list`.
- UTF-8 save comments no longer panic.
- Binary diff reports “Binary file changed.”
- 2.2 GB sparse file: existing file is omitted from snapshot/hash rows and preserved by load's >2.1 GB safeguard; it cannot be restored if missing.
- UNC path save/load: stored `//localhost/D$/...` and restored successfully.
- `clean()` Scenario 1: hash row for nonexistent save is removed.
- `clean()` Scenario 2: hash row with missing blob is removed.
- `clean()` Scenario 3: orphan blob is removed.
- Corrupt referenced blob: `clean()` still leaves/removes by reference but no validation of zstd contents.
- Root/nested files and Unicode names save/restore in ordinary cases.
- Exit 0 for all tested CLI failures (not a success).

## TODO order — recommended

1. Add load preflight: validate every blob and zstd size before changing any working-tree file; handle missing targets explicitly.
2. Implement atomic load: restore to temp files, then rename; detect file/directory conflicts first; preserve readonly mode and permissions; rollback on failure.
3. Change undo-save semantics to snapshot pre-load state before writes, or remove undo save until it is implemented correctly.
4. Reject symlinks/junctions that escape the project; use canonicalized containment checks. Retain the self-junction skip but verify external links.
5. Add nonzero exit codes for every error path and a consistent `anyhow`/CLI error result.
6. Make save transactional: database transaction around hash/save rows, staged blob writes, and cleanup of only blobs created by that save.
7. Make corrupt blob detection explicit in `diff`/load; validate zstd decompression and size.
8. Define oversized-file behavior: warn explicitly, optionally store or reference metadata, and never imply that a large file was snapshotted.
9. Add GC locking/concurrency protection and output counts/bytes; run `clean` only after save/history operations succeed.
10. Add GC tests for concurrent writes, orphan rows, missing blobs, corrupt referenced blobs, and project isolation.
11. Fix `diff a.txt` vs `diff ./a.txt` path normalization and absolute-path mismatch.
12. Remove or fix the timestamp branch-width issue for very long branch names.
13. Replace save/load SQL formatting with parameter binding and centralized 12-character hex ID validation.
14. Implement or clearly mark planned commands and remove `todo!` panics (`branch`, `merge`, `sync`, `release`, `update`).
