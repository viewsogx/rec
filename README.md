<p align="center">
  <img src="https://raw.githubusercontent.com/viewsogx/rec/main/public/logo.png" alt="rec logo" width="480">
</p>

<h1 align="center">rec</h1>

<p align="center">
  A fast, snapshot-based version control system written in Rust.
</p>

<p align="center">
  <img alt="Rust 2024" src="https://img.shields.io/badge/Rust-2024-ed2029?logo=rust&logoColor=white">
  <img alt="Status: early development" src="https://img.shields.io/badge/status-early%20development-orange">
  <img alt="Storage: SQLite + zstd" src="https://img.shields.io/badge/storage-SQLite%20%2B%20zstd-003B57?logo=sqlite&logoColor=white">
  <img alt="License: AGPL-3.0" src="https://img.shields.io/badge/license-AGPL--3.0-blue">
  <img alt="Platforms: Linux, macOS, Windows" src="https://img.shields.io/badge/platform-Linux%20%7C%20macOS%20%7C%20Windows-lightgrey">
  <a href="https://deepwiki.com/viewsogx/rec"><img src="https://deepwiki.com/badge.svg" alt="Ask DeepWiki"></a>
</p>

**rec** is the command-line engine behind [RecBase](#recbase-and-the-bigger-picture), an independent
alternative to hosted code platforms such as GitHub. It does not wrap Git. Instead, rec records
complete snapshots of a working directory: every file is hashed with **BLAKE3**, compressed with
**zstd**, and stored as a content-addressed object. A local **SQLite** database maps each save to the
files it contains.

The project is split into a reusable core library (`rec-core`) and the `rec` binary (`rec-cli`), and
is designed around a small command set. The local snapshot workflow (`init`, `save`, `list`, `load`),
`status`, `diff`, and project-local garbage collection (`clean`) are implemented. Branches, merging,
and remote sync are not implemented yet.

> [!NOTE]
> **Project status: early development.** Local snapshots, status comparison, line diffs, cleanup,
> restore, revert, and the built-in help screen are implemented. Authentication has partial local and
> remote-token support; branches, merging, sync, update, and release currently have no usable implementation.
> All restore and file-system operations should be used carefully: see [Limitations](#limitations).

## Contents

- [Why rec](#why-rec)
- [Quick start](#quick-start)
- [Commands](#commands)
- [How it works](#how-it-works)
- [Configuration](#configuration)
- [Storage layout](#storage-layout)
- [Project structure](#project-structure)
- [Roadmap](#roadmap)
- [Limitations](#limitations)
- [RecBase and the bigger picture](#recbase-and-the-bigger-picture)
- [Documentation](#documentation)
- [Contributing](#contributing)
- [License](#license)
- [Acknowledgments](#acknowledgments)

## Why rec

Git is powerful, but its command set and staging model are large. rec explores a simpler model:

- **Snapshot-based, not patch-based.** `rec save` captures the current state of the directory. There
  is no staging area and no index to manage.
- **Hash-verified content.** Every file's content is hashed with BLAKE3, which makes integrity checks
  cheap and enables deduplication.
- **Compressed at rest.** File contents are stored with zstd, so snapshots take less disk space than
  a plain copy of the project. Compression level adapts to file size.
- **Deduplicated within a project.** Identical content is stored once per project, keyed by BLAKE3
  hash, no matter how many files or saves reference it.
- **Local-first.** Saves live in a single SQLite database and object directory on your machine. No
  network connection is required for `init`, `save`, `list`, or `load`.
- **Small and inspectable.** The core is a few hundred lines of Rust, with a deliberately narrow
  command surface.
- **Designed to be self-hostable.** The planned remote protocol targets RecBase, but the goal is a
  tool that can also work with a self-hosted server.

## Quick start

### Prerequisites

- A Rust toolchain that supports **edition 2024** (Rust 1.85 or newer)
- Linux, macOS, or Windows

### Install from source

```bash
git clone https://github.com/viewsogx/rec.git
cd rec
cargo install --path rec-cli
```

The workspace root is virtual, so the package to install is `rec-cli`, not the repository root.

Verify the installation:

```bash
rec
```

With no arguments, rec prints its command reference.

Release builds are automated with [cargo-dist](https://axodotdev.github.io/cargo-dist/) and can
produce shell, PowerShell, and MSI installers for Linux, macOS, and Windows.

### Create your first snapshot

```bash
mkdir my-project
cd my-project

rec init
printf 'hello, rec\n' > notes.txt

rec save "first snapshot"
rec list 5
```

`rec init` creates a `rec.toml` file in the current directory. `rec save` walks the directory,
compresses each file, stores it once in the object store, and records the snapshot in the local
database.

Example output from `rec list 5`:

```text
SAVE LOGS - my-project - showing last 5 saves

id          timestamp                 branch  comment
f7fcc548ab  2026-12-15T12:34:56Z    main    first snapshot
```

Restore a snapshot by passing its ID to `rec load`:

```bash
rec load f7fcc548ab
```

`rec load` reads and decompresses the files captured by the requested save, overwrites matching
working files, and deletes files not present in that save. Files excluded via `ignore` are left alone,
and `rec.toml` is not written during restoration. After a successful restore, rec adds a save marked
`<< Loaded save: <id> >>`; this marker is currently created after restoration and does not guarantee
a faithful snapshot of the pre-load state.

## Commands

| Command              | Alias    | Status        | Description                                                |
| -------------------- | -------- | ------------- | ---------------------------------------------------------- |
| `rec init`           | `rec i`  | **Available** | Create `rec.toml` and initialize the project               |
| `rec save <message>` | `rec s`  | **Available** | Snapshot the current working directory                     |
| `rec list <limit>`   | `rec ls` | **Available** | Show the most recent saves                                 |
| `rec load <save-id>` | `rec ld` | **Available** | Restore the working directory from a save                  |
| `rec status`         | `rec ss` | **Available** | Compare the working directory with the last save           |
| `rec diff <file>`    | `rec d`  | **Available** | Show line changes between a working file and the last save |
| `rec clean`          | `rec gc` | **Available** | Remove orphaned database rows and project blobs            |
| `rec revert`         | `rec rev`| **Available** | Restore the most recent non-generated save                 |
| `rec help`           | `rec h`  | **Available** | Print the built-in command reference                       |
| `rec login`          | `rec lg` | Partial       | Validate credentials and store a local/remote auth token   |
| `rec branch`         | `rec b`  | Not implemented | Reserved command name; currently panics                     |
| `rec merge`          | `rec m`  | Not implemented | Reserved command name; currently panics                     |
| `rec sync`           | `rec sy` | Not implemented | Reserved command name; currently panics                     |
| `rec update`         | `rec up` | Not implemented | Reserved command name; currently panics                     |
| `rec release`        | `rec rel`| Not implemented | Reserved command name; currently panics                     |

> [!IMPORTANT]
> There is no `log` or `push` command. History is shown with `rec list` (or `rec ls`).
> `rec` with no arguments prints the built-in command reference. `branch`, `merge`, `sync`, `update`,
> and `release` are dispatchable names but currently contain `todo!` implementations and will panic.
> `login` is partially implemented; `revert` restores the latest ordinary save without restoring by ID.

### Common workflows

#### Inspect recent history

```bash
rec list 10
```

The newest saves are shown first. Timestamps are formatted as RFC3339 UTC. Comments longer than
20 characters are truncated in the table.

#### Check the current working tree

```bash
rec status
rec diff path/to/file.txt
```

`status` compares the working directory with the most recent save and reports created, deleted, and
modified files. For text files, `diff` prints the LCS-based line changes against the last saved
version. Binary files that differ are reported with `Binary file changed`; directory-only and
empty-directory changes are not represented as file saves.

#### Return to an earlier snapshot

```bash
rec list 20
rec load <save-id>
```

To restore the most recent ordinary save, including all files and deletions represented by that save:

```bash
rec revert
```

`revert` is implemented in the core and CLI. It loads the newest save whose `generated` flag is false,
so generated load snapshots are not selected by default. It does not provide a transaction or rollback yet.

#### Keep build output out of snapshots

Add file or directory names to the `ignore` list in `rec.toml`:

```toml
[config]
name = "my-project"
ignore = ["target", ".git", "node_modules", "*.md"]
remotes = ["recbase.live"]
branch = "main"
id = "9ccc861b1132"
```

`ignore` entries are compiled as glob patterns and also matched recursively with `**/` and `/**`
variants. For example, `target` matches a directory or path named `target` at any depth, while
`*.md` matches Markdown files beneath the project. `rec.toml` is always ignored by the built-in
matcher. Invalid glob patterns produce an error from the core library.

## How it works

```mermaid
flowchart LR
    A[Working directory] -->|rec save| B[Walk files]
    B --> C[BLAKE3 hash]
    C --> D{Project blob exists?}
    D -->|no| E[zstd compress]
    E --> F[(project object store<br/>objects/project-id/hash)]
    D -->|yes| G[(hashes table)]
    F --> G
    B --> H[(saves table)]
    I[rec load save-id] --> G
    G --> F
    F -->|decompress| J[Restore files]
    J --> K[Delete files not in save]
```

A save performs these steps:

1. **Walk** the working directory recursively, skipping names matched by `ignore`.
2. **Hash** each file with BLAKE3, then **compress** it with zstd using a level based on file size
   (3 for small files, 7 above 4 MB, 12 above 500 MB).
3. **Store** the compressed bytes at `objects/<project-id>/<blake3-hash>`, skipping the write if a
   project-local blob with that hash already exists.
4. **Insert** one row per file into `hashes_<project-id>` and one row into `saves_<project-id>`.

Files larger than 2.1 GB are skipped and reported by name and size.

`rec load` queries the file rows for the given save ID, reads and decompresses each blob, and writes
the contents back to their recorded paths. It then deletes files and directories that are not part
of the save, skipping ignored names. Empty directories are not stored in saves, so they are removed
during loading as well. After restoring, `rec load` creates a new save with the comment
`<< Loaded save: <id> >>`. Because that save is created after the files have been restored, its
contents reflect the restored state rather than a verified snapshot of the pre-load state.

Snapshots and object lookups are namespaced per project ID, so multiple projects can share one local
database and avoid table collisions. Blob storage is also organized by project ID; identical content
is deduplicated between saves and files in the same project, but not by the current implementation
between different projects.

## Configuration

Every rec project is identified by a `rec.toml` file in its root:

```toml
[config]
name = "some-project"
ignore = ["target", ".gitignore", ".git"]
remotes = ["recbase.live"]
branch = "main"
id = "9ccc861b1132"
```

| Key      | Type              | Description                                                                      |
| -------- | ----------------- | -------------------------------------------------------------------------------- |
| `name`   | string            | Human-readable project name, shown by `rec list`                                 |
| `ignore` | array of strings  | Glob patterns excluded from snapshots; `rec.toml` is always excluded             |
| `remotes` | array of strings | Remote hosts used by authentication and the planned sync workflow                 |
| `branch`  | string           | Active branch name recorded with each save                                       |
| `id`      | string (optional)| Twelve-character hexadecimal project ID used to namespace database tables and blobs |

`rec init` generates the project name from the current directory and assigns a random project ID.
If `id` is missing when a command runs, rec generates one and appends it to `rec.toml`. The default
`recbase.live` remote is a placeholder host until the sync protocol is implemented.

> [!WARNING]
> `rec.toml` is part of the working directory, so it is included in snapshots unless you add it to
> `ignore`. `rec load` deliberately skips writing `rec.toml` during a restore, so the project
> configuration stays as it is on disk, but the file is still part of the recorded save.

## Storage layout

rec uses the platform data directory returned by the [`dirs`](https://crates.io/crates/dirs) crate,
then appends `.rec`:

```text
<data-dir>/.rec/
├── db/data.sqlite                    SQLite database with per-project tables
└── objects/<project-id>/<blake3-hash> project-local compressed file contents
```

| Platform | Default location                                    |
| -------- | --------------------------------------------------- |
| Linux    | `~/.local/share/.rec/db/data.sqlite`                |
| macOS    | `~/Library/Application Support/.rec/db/data.sqlite` |
| Windows  | `%APPDATA%\.rec\db\data.sqlite`                     |

On Windows the `.rec` directory is marked hidden.

This release uses `.rec/objects` for compressed blobs. It does not automatically migrate blobs
from older `.rec/data/<project-id>/` directories. Rename or copy that directory to
`.rec/objects/` before using existing snapshots, and back up the database and object directories
first.

The database contains two tables per project:

- `saves_<project-id>` — save ID, millisecond timestamp, branch, and save message
- `hashes_<project-id>` — row ID, save ID, absolute file path, BLAKE3 hash, and original size

The `hashes` table has an index on `hash`, which supports object lookups and prepares the ground for
sync. Deleting the database and object directory deletes all local snapshot history; the working
directory is not affected.

## Project structure

```text
Cargo.toml            Workspace manifest (members: rec-core, rec-cli)
dist-workspace.toml   cargo-dist release configuration
rec.toml              rec's own project config, used to snapshot this repository
rec-core/             Core library: snapshot, restore, and query logic
├── src/lib.rs        init, save, load, list, status, diff
├── src/models.rs     Project, Config, File, Save, and ignore matching
└── src/utils.rs      ID generation, timestamps, path normalization
rec-cli/              CLI crate that produces the `rec` binary
├── src/main.rs       Argument parsing, command dispatch, and timing
├── src/auth.rs       Password prompts, local credentials, and remote login
├── src/project.rs    rec.toml loading and local database setup
├── src/help.rs       Help screen and unknown-command suggestions
├── src/commands.rs   Command registry and command module re-exports
├── src/commands/     One module per command implementation
└── wix/main.wxs      Windows MSI installer template
public/logo.png       Logo used at the top of this README
.github/workflows/    Release automation generated by cargo-dist
```

## Roadmap

The next milestones move rec from a local snapshot tool toward the full RecBase workflow:

- [ ] Make save and restore operations transactional and resilient
- [ ] Support project-relative paths and safely handle copied or moved projects
- [ ] Add symlink and junction-loop protection
- [ ] Improve status and diff for binary and large files
- [ ] Branches and merging — named lines of history with conflict handling
- [ ] Remote authentication — personal access tokens for the CLI
- [ ] Object sync — upload only missing objects, update branches on fast-forward
- [ ] `sync` — clone a remote project and pull new snapshots
- [ ] Cross-platform release binaries for Linux, macOS, and Windows
- [ ] Automated tests and benchmarks against Git
- [ ] Optional Git compatibility, if time allows

## Limitations

rec is a working prototype, not a finished version control system. Current limitations include:

- **Local only.** There is no authentication, remote transport, `push`, or `sync` yet.
- **Known restore hazards.** Restore is not yet transactional: sequential writes and deletes can
  leave a partially restored project if a file is missing, unreadable, or conflicts with a directory.
  Read-only targets, junctions or symlinks, copied-project absolute paths, and corrupt blobs are not
  handled safely in every case.
- **Undo-save semantics are incomplete.** `rec load` currently creates the undo save after restore.
  It therefore does not reliably capture the exact pre-load working state.
- **No branch or merge implementation.** Branches are recorded as a configuration string, but branch
  creation, switching, and merging are not implemented.
- **Absolute paths in saves.** File rows currently store canonical absolute paths, so a save is tied
  to the directory it was taken from. Moving or copying a project can make existing history point at
  the original location.
- **Ignore behavior is glob-based here.** `ignore` entries are compiled with `globset` patterns and
  `rec.toml` is always excluded by the built-in matcher. The README previously described substring
  matching, but the current implementation also supports some standard glob forms and always matches
  entries recursively.
- **Overwrite on restore.** `rec load` writes files directly and does not detect conflicting local
  changes.
- **Destructive restore.** `rec load` deletes files and directories that are not part of the save,
  except ignored names. Empty directories are not stored in saves, so they are removed during
  loading too.
- **No encryption at rest.** The local SQLite database and object store are protected only by
  filesystem permissions.
- **No automated test suite.** There are currently no Rust unit or integration test modules in the
  repository. Behavior is verified through manual rebuild and command tests.
- **CLI errors do not set useful exit codes.** Many validation and runtime errors print a message but
  leave the process at its default successful exit status.
- **Symlinks and junctions are not safely handled.** Path canonicalization may follow loops or escape
  the project, and junction loops can overflow the save traversal stack.
- **No save or GC transaction.** Database rows, blobs, and garbage collection can be left inconsistent
  by interrupted operations or concurrent processes.

## RecBase and the bigger picture

rec is one half of **RecBase**, an independent version control and hosting platform.
RecBase adds a web application on top of the rec object model:

- public and private repositories
- code, history, and diff browsing
- issues ("Rec Tickets") with comments and merge workflows
- collaborators, stars, and search
- a REST API shared by the web client and the CLI

The planned sync protocol is content-aware: the client asks the server which objects are missing,
uploads only those objects, and advances a branch only when the change is fast-forward. Identical
content is stored once, which keeps repeated and large uploads small. Pull and clone use the same
mechanism in reverse.

The wider stack is planned as a Rust CLI (with Axum for the REST API), a Laravel backend with Argon2
password hashing, a Next.js and TypeScript frontend, PostgreSQL for platform metadata, and SQLite
plus the filesystem for object storage, deployed with Docker Compose and Caddy.

> rec itself is intended to remain usable without RecBase and to support self-hosted deployments.

## Documentation

- [RecBase concept plan](https://docs.google.com/document/d/1XpWD2wXjzqz7aDenJ0yF6V91XEgTAQqjtn5mE9O392U/edit?usp=drive_link)
  — the original design document (Hungarian; access may be restricted to project members)
- Run `rec` with no arguments for the built-in command reference

## Contributing

rec is an early-stage project and contributions are welcome. Before opening a large pull request,
please open an issue so the approach can be discussed first.

```bash
git clone https://github.com/viewsogx/rec.git
cd rec
cargo build
cargo run -p rec-cli
```

Please keep changes consistent with the existing workspace layout and command style, and place
reusable logic in `rec-core` rather than in the CLI. There is no test suite yet; adding one is part
of the roadmap.

## License

rec is licensed under the **GNU Affero General Public License v3.0**. See [LICENSE](LICENSE) for the
full text.

## Acknowledgments

rec and RecBase are developed as a school capstone project by:

- **Kizmus Noel** — project management, core library, rec CLI (object store, snapshots, diff,
  branches, merging, sync client)
- **Szabó Péter** — RecBase server (authentication, API, sync endpoints, tickets, infrastructure)
- **Brückner Artúr Benedek** — frontend, documentation, packaging, and releases

Consultant: **Sándor László**

Built with [Rust](https://www.rust-lang.org/), [SQLite](https://sqlite.org/),
[BLAKE3](https://github.com/BLAKE3-team/BLAKE3), [zstd](https://github.com/facebook/zstd),
[rusqlite](https://github.com/rusqlite/rusqlite), and [cargo-dist](https://axodotdev.github.io/cargo-dist/).
The planned REST API uses [Axum](https://github.com/tokio-rs/axum).
