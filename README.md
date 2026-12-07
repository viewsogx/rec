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
</p>

**rec** is the command-line engine behind [RecBase](#recbase-and-the-bigger-picture), an independent
alternative to hosted code platforms such as GitHub. It does not wrap Git. Instead, rec records
complete snapshots of a working directory: every file is hashed with **BLAKE3**, compressed with
**zstd**, and stored as a content-addressed object. A local **SQLite** database maps each save to the
files it contains.

The project is split into a reusable core library (`rec-core`) and the `rec` binary (`rec-cli`), and
is designed around a small, predictable command set. The snapshot workflow (`init`, `save`, `list`,
`load`) works today; `status` and `diff` are wired up but still return placeholder data, and
branches, merging, and remote sync are on the roadmap.

> [!NOTE]
> **Project status: early development.** The local snapshot workflow is functional, but rec is not
> yet a replacement for Git. Commands marked **Planned** below are listed in `rec`'s help output but
> are not implemented yet. `status` and `diff` are **stubs**: they accept the right arguments but
> return hard-coded sample output.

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
- **Deduplicated locally.** Identical content is stored once per machine, keyed by its BLAKE3 hash,
  no matter how many files, saves, or projects reference it.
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

id              timestamp       branch  comment
f7fcc548        1795335250089   main    first snapshot
```

Restore a snapshot by passing its ID to `rec load`:

```bash
rec load f7fcc548
```

`rec load` first records a new save of the current state (so the restore itself is undoable), then
overwrites the files captured in the requested save. Files created after that save are deleted;
files excluded via the `ignore` list are left alone, and `rec.toml` is never overwritten by a load.

## Commands

| Command              | Alias    | Status        | Description                                       |
| -------------------- | -------- | ------------- | ------------------------------------------------- |
| `rec init`           | `rec i`  | **Available** | Create `rec.toml` and initialize the project      |
| `rec save <message>` | `rec s`  | **Available** | Snapshot the current working directory            |
| `rec list <limit>`   | `rec ls` | **Available** | Show the most recent saves                        |
| `rec load <save-id>` | `rec ld` | **Available** | Restore the working directory from a save         |
| `rec status`         | `rec ss` | Stub          | Show modified files compared with the last save   |
| `rec diff <file>`    | `rec d`  | Stub          | Show differences between a working file and a save|
| `rec branch`         | `rec b`  | Planned       | List, create, or switch branches                  |
| `rec merge`          | `rec m`  | Planned       | Merge another branch into the current one         |
| `rec login`          | `rec lg` | Planned       | Authenticate with a RecBase remote                |
| `rec push`           | `rec p`  | Planned       | Upload missing objects to a remote                |
| `rec sync`           | `rec sy` | Planned       | Clone a remote project or pull its latest changes |

> [!IMPORTANT]
> There is no `log` command. History is shown with `rec list` (or `rec ls`).
> `rec` with no arguments lists every command in the design, including planned ones. The `status`
> and `diff` entries currently return placeholder output while their implementations are in
> progress.

### Common workflows

#### Inspect recent history

```bash
rec list 10
```

The newest saves are shown first. Comments longer than 20 characters are truncated in the table.

#### Return to an earlier snapshot

```bash
rec list 20
rec load <save-id>
```

#### Keep build output out of snapshots

Add file or directory names to the `ignore` list in `rec.toml`:

```toml
[config]
name = "my-project"
ignore = ["target", ".git", "node_modules", "*.md"]
remote = "https://recbase.live/[username]"
branch = "main"
id = "9ccc861b"
```

`ignore` entries are matched against the path as substrings. A leading or trailing `*` is allowed
and is stripped before matching, so `*.md` matches any path containing `.md` and `Cargo*` matches
any path containing `Cargo`. Entries without a wildcard are anchored with a leading `/`, which makes
`target` match a `target` directory at any depth. This is a subset of glob syntax, not a full glob
implementation.

## How it works

```mermaid
flowchart LR
    A[Working directory] -->|rec save| B[Walk files]
    B --> C[BLAKE3 hash]
    C --> D{Blob exists?}
    D -->|no| E[zstd compress]
    E --> F[(object store<br/>data/&lt;hash&gt;)]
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
3. **Store** the compressed bytes at `data/<blake3-hash>`, skipping the write if a blob with that
   hash already exists.
4. **Insert** one row per file into `hashes_<project-id>` and one row into `saves_<project-id>`.

Files larger than 2.1 GB are skipped and reported by name and size.

`rec load` queries the file rows for the given save ID, reads and decompresses each blob, and writes
the contents back to their recorded paths. It then deletes files and directories that are not part
of the save, skipping ignored names. Empty directories are not stored in saves, so they are removed
during loading as well. Before restoring, `rec load` creates a new save with the comment
`<< Loaded save: <id> >>` so the previous working state is preserved in history.

Because snapshots and object lookups are namespaced per project ID, multiple projects can share one
local database and one object store without colliding. The object store is shared globally by
content, so identical files are stored only once even across projects.

## Configuration

Every rec project is identified by a `rec.toml` file in its root:

```toml
[config]
name = "some-project"
ignore = ["target", ".gitignore", ".git"]
remote = "https://recbase.live/[username]"
branch = "main"
id = "9ccc861b"
```

| Key      | Type             | Description                                                        |
| -------- | ---------------- | ------------------------------------------------------------------ |
| `name`   | string           | Human-readable project name, shown by `rec list`                   |
| `ignore` | array of strings | Path substrings excluded from snapshots (supports `*` prefix/suffix) |
| `remote` | string           | Remote project URL used by the planned sync commands               |
| `branch` | string           | Active branch name recorded with each save                         |
| `id`     | string (optional)| Eight-character project ID used to namespace local database tables |

`rec init` generates the project name from the current directory and assigns a random project ID.
If `id` is missing when a command runs, rec generates one and appends it to `rec.toml`. The `remote`
value is a placeholder until remote support is implemented.

> [!WARNING]
> `rec.toml` is part of the working directory, so it is included in snapshots unless you add it to
> `ignore`. `rec load` deliberately skips writing `rec.toml` during a restore, so the project
> configuration stays as it is on disk, but the file is still part of the recorded save.

## Storage layout

rec uses the platform data directory returned by the [`dirs`](https://crates.io/crates/dirs) crate,
then appends `.rec`:

```text
<data-dir>/.rec/
├── db/data.sqlite      SQLite database with per-project tables
└── data/<blake3-hash>  compressed file contents (content-addressed objects)
```

| Platform | Default location                                      |
| -------- | ----------------------------------------------------- |
| Linux    | `~/.local/share/.rec/db/data.sqlite`                  |
| macOS    | `~/Library/Application Support/.rec/db/data.sqlite`   |
| Windows  | `%APPDATA%\.rec\db\data.sqlite`                       |

On Windows the `.rec` directory is marked hidden.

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
├── src/main.rs       Argument parsing, command dispatch, and output
├── src/commands.rs   Command registry used by the help screen
└── wix/main.wxs      Windows MSI installer template
public/logo.png       Logo used at the top of this README
.github/workflows/    Release automation generated by cargo-dist
```

## Roadmap

The next milestones move rec from a local snapshot tool toward the full RecBase workflow:

- [ ] `status` — replace the stub with a real comparison against the last save
- [ ] `diff` — render line-level differences for a working file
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
- **Incomplete comparison.** `status` and `diff` are stubs that return fake data; branches and
  merging are not implemented.
- **Absolute paths in saves.** File rows store canonical absolute paths, so a save is tied to the
  directory it was taken from. Moving or copying a project does not relocate its history.
- **Approximate ignores.** `ignore` uses substring matching with optional leading/trailing `*`; it
  does not support full glob syntax (`**`, character classes, negation).
- **Overwrite on restore.** `rec load` writes files directly and does not detect conflicting local
  changes.
- **Destructive restore.** `rec load` deletes files and directories that are not part of the save,
  except ignored names. Empty directories are not stored in saves, so they are removed during
  loading too.
- **No encryption at rest.** The local SQLite database and object store are protected only by
  filesystem permissions.
- **No automated test suite.** Tests and benchmarks are planned.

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
