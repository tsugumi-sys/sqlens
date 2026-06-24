mod decode;
mod header;

use std::{env, fs, io::Read, process};

use header::{DATABASE_HEADER_FIELDS, DATABASE_HEADER_SIZE, HeaderField};

struct Row {
    offset: String,
    size: String,
    field: String,
    raw_bytes: String,
    value: String,
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();

    match args.as_slice() {
        [_, command, path] if command == "header" => {
            let header = read_database_header(path)?;

            validate_sqlite_header(&header)?;
            render_header(&header);
            Ok(())
        }
        [program, ..] => Err(format!("usage: {program} header <database-file>")),
        [] => Err("usage: sqlens header <database-file>".to_string()),
    }
}

fn read_database_header(path: &str) -> Result<[u8; DATABASE_HEADER_SIZE], String> {
    let mut file =
        fs::File::open(path).map_err(|error| format!("failed to open {path}: {error}"))?;
    let mut header = [0; DATABASE_HEADER_SIZE];

    file.read_exact(&mut header)
        .map_err(|error| format!("failed to read SQLite database header from {path}: {error}"))?;

    Ok(header)
}

fn validate_sqlite_header(header: &[u8]) -> Result<(), String> {
    const SQLITE_SIGNATURE: &[u8; 16] = b"SQLite format 3\0";

    if &header[..16] == SQLITE_SIGNATURE {
        Ok(())
    } else {
        Err("not a SQLite 3 database file".to_string())
    }
}

fn render_header(header: &[u8]) {
    let rows: Vec<Row> = DATABASE_HEADER_FIELDS
        .iter()
        .map(|field| row_from_field(header, field))
        .collect();

    render_table(&rows);
}

fn row_from_field(header: &[u8], field: &HeaderField) -> Row {
    debug_assert!(!field.description.is_empty());

    let raw = &header[field.offset..field.offset + field.size];

    Row {
        offset: field.offset.to_string(),
        size: field.size.to_string(),
        field: field.name.to_string(),
        raw_bytes: format_raw_bytes(raw),
        value: (field.decode)(raw),
    }
}

fn format_raw_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn render_table(rows: &[Row]) {
    let headers = ["Offset", "Size", "Field", "Raw Bytes", "Value"];
    let widths = column_widths(&headers, rows);

    print_border('┌', '┬', '┐', &widths);
    print_row(&headers, &widths);
    print_border('├', '┼', '┤', &widths);

    for row in rows {
        let cells = [
            row.offset.as_str(),
            row.size.as_str(),
            row.field.as_str(),
            row.raw_bytes.as_str(),
            row.value.as_str(),
        ];
        print_row(&cells, &widths);
    }

    print_border('└', '┴', '┘', &widths);
}

fn column_widths(headers: &[&str; 5], rows: &[Row]) -> [usize; 5] {
    let mut widths = headers.map(str::len);

    for row in rows {
        let cells = [
            row.offset.as_str(),
            row.size.as_str(),
            row.field.as_str(),
            row.raw_bytes.as_str(),
            row.value.as_str(),
        ];

        for (index, cell) in cells.iter().enumerate() {
            widths[index] = widths[index].max(cell.len());
        }
    }

    widths
}

fn print_border(left: char, middle: char, right: char, widths: &[usize; 5]) {
    print!("{left}");
    for (index, width) in widths.iter().enumerate() {
        print!("{}", "─".repeat(width + 2));
        if index == widths.len() - 1 {
            println!("{right}");
        } else {
            print!("{middle}");
        }
    }
}

fn print_row(cells: &[&str; 5], widths: &[usize; 5]) {
    print!("│");
    for (cell, width) in cells.iter().zip(widths) {
        print!(" {cell:<width$} │");
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_raw_bytes_as_uppercase_hex() {
        assert_eq!(format_raw_bytes(&[0, 16, 255]), "00 10 FF");
    }

    #[test]
    fn rejects_non_sqlite_header() {
        let header = [0; DATABASE_HEADER_SIZE];

        assert_eq!(
            validate_sqlite_header(&header),
            Err("not a SQLite 3 database file".to_string())
        );
    }
}
