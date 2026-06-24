pub fn decode_header_string(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .trim_end_matches('\0')
        .to_string()
}

pub fn decode_page_size(bytes: &[u8]) -> String {
    let raw = u16::from_be_bytes([bytes[0], bytes[1]]);
    let page_size = if raw == 1 { 65_536 } else { raw as u32 };

    page_size.to_string()
}

pub fn decode_file_format_version(bytes: &[u8]) -> String {
    match bytes[0] {
        1 => "rollback journal".to_string(),
        2 => "WAL".to_string(),
        n => format!("unknown ({n})"),
    }
}

pub fn decode_reserved_space(bytes: &[u8]) -> String {
    format!("{} bytes", bytes[0])
}

pub fn decode_payload_fraction(bytes: &[u8]) -> String {
    bytes[0].to_string()
}

pub fn decode_u32(bytes: &[u8]) -> String {
    u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]).to_string()
}

pub fn decode_schema_format(bytes: &[u8]) -> String {
    match u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) {
        1 => "1".to_string(),
        2 => "2".to_string(),
        3 => "3".to_string(),
        4 => "4".to_string(),
        n => format!("unknown ({n})"),
    }
}

pub fn decode_text_encoding(bytes: &[u8]) -> String {
    match u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) {
        1 => "UTF-8".to_string(),
        2 => "UTF-16le".to_string(),
        3 => "UTF-16be".to_string(),
        n => format!("unknown ({n})"),
    }
}

pub fn decode_vacuum_mode(bytes: &[u8]) -> String {
    match u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) {
        0 => "false".to_string(),
        n => format!("true ({n})"),
    }
}

pub fn decode_application_id(bytes: &[u8]) -> String {
    let value = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    format!("{value} (0x{value:08X})")
}

pub fn decode_sqlite_version(bytes: &[u8]) -> String {
    let value = u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
    let major = value / 1_000_000;
    let minor = value / 1_000 % 1_000;
    let patch = value % 1_000;

    format!("{major}.{minor}.{patch} ({value})")
}

pub fn decode_reserved_for_expansion(bytes: &[u8]) -> String {
    if bytes.iter().all(|byte| *byte == 0) {
        "all zero".to_string()
    } else {
        "non-zero".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_page_size_one_as_65536() {
        assert_eq!(decode_page_size(&[0, 1]), "65536");
    }

    #[test]
    fn decodes_journal_versions() {
        assert_eq!(decode_file_format_version(&[1]), "rollback journal");
        assert_eq!(decode_file_format_version(&[2]), "WAL");
        assert_eq!(decode_file_format_version(&[9]), "unknown (9)");
    }

    #[test]
    fn decodes_sqlite_version_number() {
        assert_eq!(
            decode_sqlite_version(&[0x00, 0x2E, 0x8D, 0xF8]),
            "3.51.0 (3051000)"
        );
    }
}
