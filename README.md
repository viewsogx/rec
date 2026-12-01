# rec

`rec` is a local snapshot-based version control CLI written in Rust. It saves the files in a project directory, lets you browse saved snapshots, and restores a snapshot when needed. Snapshot data is stored locally in a SQLite database with compressed, content-hashed file data.

> `rec` is an early-stage project. The current CLI implements project initialization, saving, listing, and restoring snapshots; remote sync, branches, and other commands shown in the help listing are not yet available.

## Install

You need Rust and Cargo with support for the Rust 2024 edition (Rust 1.85 or newer).

Build and install the CLI from a clone of this repository:

```sh
cargo install --path rec-cli
```

Or run it directly from the repository:

```sh
cargo run -p rec-cli -- --help
```

## Quick start

From the directory you want to track:

```sh
rec init
rec save "Starting point"
rec list 10
```

`init` creates a `rec.toml` project configuration. `save` records a snapshot and its message. `list` displays the most recent snapshots; use the ID shown there to restore one:

```sh
rec load <save-id>
```

The CLI also accepts these aliases: `i` for `init`, `s` for `save`, `ls` for `list`, and `ld` for `load`. Running `rec` without a command displays the command help.

## Project configuration

`rec init` creates a `rec.toml` file in the current directory. It contains the project name, current branch, remote URL, ignore patterns, and project ID. For example:

```toml
[config]
name = "my-project"
branch = "main"
remote = "https://recbase.live/my-user"
ignore = ["target", "node_modules"]
id = "your-project-id"
```

Ignore entries are matched against normalized file paths. Update the `ignore` list to exclude generated files or directories from snapshots. The remote setting is recorded in the configuration, but remote operations are not currently implemented.

## Snapshot storage and restore behavior

Snapshot metadata and file data are kept on the local machine in the platform's application data directory under `.rec`; they are not stored inside the project directory. Files larger than approximately 2.1 GB are skipped and reported.

**Restoring a snapshot changes the working directory:** `rec load` saves the current state first, restores the selected snapshot, overwrites matching files, and removes unignored files that are not part of that snapshot. Ignored files are left untouched. Keep an independent backup of important data before restoring.

## Development

Run the workspace tests with:

```sh
cargo test --workspace
```

The workspace contains `rec-cli` (the `rec` executable) and `rec-core` (snapshot and storage functionality).

## License

See [LICENSE](LICENSE).
