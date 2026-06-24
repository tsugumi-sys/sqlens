# sqlens Design Doc (MVP)

## Goal

`sqlens` is a CLI tool for inspecting SQLite database files.

The first milestone focuses only on the SQLite Database Header (first 100 bytes of the file).

Example:

```bash
sqlens header sample.db
```

Output:

```text
┌────────┬──────┬─────────────────┬─────────────┬────────────────────┐
│ Offset │ Size │ Field           │ Raw Bytes   │ Value              │
├────────┼──────┼─────────────────┼─────────────┼────────────────────┤
│ 0      │ 16   │ header_string   │ 53 51 ...   │ SQLite format 3    │
│ 16     │ 2    │ page_size       │ 10 00       │ 4096               │
│ 18     │ 1    │ write_version   │ 02          │ WAL                │
│ 19     │ 1    │ read_version    │ 02          │ WAL                │
└────────┴──────┴─────────────────┴─────────────┴────────────────────┘
```

---

## Non Goals

The MVP intentionally does not support:

* B-Tree pages
* WAL parsing
* Freelist inspection
* Record decoding
* SQLite diffing
* Multiple database formats

Only the first 100 bytes (Database Header) are parsed.

---

## Architecture

The tool is metadata-driven.

Each SQLite header field is represented by a `HeaderField` definition.

A field definition contains:

* offset
* size
* field name
* description
* decode function

The parser iterates through all field definitions and renders them as rows.

```text
database file
      │
      ▼
read first 100 bytes
      │
      ▼
DATABASE_HEADER_FIELDS
      │
      ▼
decode field values
      │
      ▼
table output
```

---

## File Structure

```text
src/
├── main.rs
├── header.rs
└── decode.rs
```

### main.rs

Responsibilities:

* parse CLI arguments
* read SQLite file
* load first 100 bytes
* invoke renderer

### header.rs

Contains header metadata definitions.

### decode.rs

Contains byte decoding functions.

---

## Core Types

### HeaderField

```rust
pub struct HeaderField {
    pub offset: usize,
    pub size: usize,
    pub name: &'static str,
    pub description: &'static str,
    pub decode: fn(&[u8]) -> String,
}
```

---

## Header Definitions

Example:

```rust
pub const DATABASE_HEADER_FIELDS: &[HeaderField] = &[
    HeaderField {
        offset: 0,
        size: 16,
        name: "header_string",
        description: "SQLite file signature",
        decode: decode_header_string,
    },
    HeaderField {
        offset: 16,
        size: 2,
        name: "page_size",
        description: "Database page size",
        decode: decode_page_size,
    },
    HeaderField {
        offset: 18,
        size: 1,
        name: "write_version",
        description: "Rollback journal or WAL",
        decode: decode_file_format_version,
    },
];
```

---

## Decode Functions

Example:

```rust
pub fn decode_page_size(bytes: &[u8]) -> String {
    let raw = u16::from_be_bytes([bytes[0], bytes[1]]);

    let page_size = if raw == 1 {
        65536
    } else {
        raw as u32
    };

    page_size.to_string()
}
```

```rust
pub fn decode_file_format_version(bytes: &[u8]) -> String {
    match bytes[0] {
        1 => "rollback journal".to_string(),
        2 => "WAL".to_string(),
        n => format!("unknown ({n})"),
    }
}
```

---

## Parsing Flow

```rust
let header = &file_bytes[..100];

for field in DATABASE_HEADER_FIELDS {
    let raw =
        &header[field.offset..field.offset + field.size];

    let value = (field.decode)(raw);

    // render row
}
```

No intermediate SQLite header struct is required in MVP.

The tool directly maps:

```text
bytes
  ↓
field definition
  ↓
decoded value
  ↓
output row
```

---

## Future Extensions

Potential future commands:

```bash
sqlens page sample.db 1
sqlens wal sample.db-wal
sqlens freelist sample.db
sqlens diff a.db b.db
```

When page-level inspection is added, additional field sets can be introduced:

```rust
BTREE_PAGE_HEADER_FIELDS
WAL_HEADER_FIELDS
```

without changing the overall architecture.

The MVP should remain focused on a single responsibility:

**Inspect and visualize the SQLite Database Header.**

## Appendix

### SQLite header layout

Offset	Size	Description
0	16	The header string: "SQLite format 3\000"
16	2	The database page size in bytes. Must be a power of two between 512 and 32768 inclusive, or the value 1 representing a page size of 65536.
18	1	File format write version. 1 for legacy; 2 for WAL.
19	1	File format read version. 1 for legacy; 2 for WAL.
20	1	Bytes of unused "reserved" space at the end of each page. Usually 0.
21	1	Maximum embedded payload fraction. Must be 64.
22	1	Minimum embedded payload fraction. Must be 32.
23	1	Leaf payload fraction. Must be 32.
24	4	File change counter.
28	4	Size of the database file in pages. The "in-header database size".
32	4	Page number of the first freelist trunk page.
36	4	Total number of freelist pages.
40	4	The schema cookie.
44	4	The schema format number. Supported schema formats are 1, 2, 3, and 4.
48	4	Default page cache size.
52	4	The page number of the largest root b-tree page when in auto-vacuum or incremental-vacuum modes, or zero otherwise.
56	4	The database text encoding. A value of 1 means UTF-8. A value of 2 means UTF-16le. A value of 3 means UTF-16be.
60	4	The "user version" as read and set by the user_version pragma.
64	4	True (non-zero) for incremental-vacuum mode. False (zero) otherwise.
68	4	The "Application ID" set by PRAGMA application_id.
72	20	Reserved for expansion. Must be zero.
92	4	The version-valid-for number.
96	4	SQLITE_VERSION_NUMBER
