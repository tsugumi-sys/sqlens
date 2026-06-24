# sqlens

`sqlens` is a CLI tool for inspecting SQLite database files.

The current MVP focuses on the SQLite database header: the first 100 bytes of a
SQLite database file.

## Usage

```bash
cargo run -- header path/to/database.db
```

Example:

```bash
cargo run -- header sample.db
```

The command prints a table with each header field's offset, size, field name,
raw bytes, and decoded value.

## Development

Run the test suite:

```bash
cargo test
```

Check formatting:

```bash
cargo fmt --check
```

## Scope

The MVP intentionally only parses the SQLite database header. It does not parse
B-tree pages, WAL files, freelists, records, or schema objects yet.
