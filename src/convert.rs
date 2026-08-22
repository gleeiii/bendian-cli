#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endian {
    Big,
    Little,
}

impl Endian {
    pub fn parse(raw: &str) -> Result<Self, String> {
        match raw {
            "le" | "little" => Ok(Endian::Little),
            "be" | "big" => Ok(Endian::Big),
            _ => Err(format!("unknown endian {raw:?}; use le or be")),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedValue {
    pub value: u128,
    pub width: usize,
}

pub fn parse_hex(input: &str) -> Result<ParsedValue, String> {
    let raw = input.trim();
    let digits = raw
        .strip_prefix("0x")
        .or_else(|| raw.strip_prefix("0X"))
        .ok_or_else(|| "input must start with 0x".to_string())?;
    let digits: String = digits.chars().filter(|c| *c != '_').collect();
    if digits.is_empty() {
        return Err("hex value has no digits".to_string());
    }
    if digits.len() > 32 {
        return Err("hex value must fit in 16 bytes".to_string());
    }
    if digits.len() % 2 != 0 {
        return Err("hex value needs an even number of digits".to_string());
    }
    if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err("hex value contains non-hex characters".to_string());
    }
    let value = u128::from_str_radix(&digits, 16)
        .map_err(|_| "hex value is out of range".to_string())?;
    Ok(ParsedValue {
        value,
        width: digits.len() / 2,
    })
}

pub fn swap_endian(value: u128, width: usize) -> u128 {
    let mut out = 0u128;
    for i in 0..width {
        let byte = (value >> (i * 8)) & 0xff;
        out = (out << 8) | byte;
    }
    out
}

pub fn format_hex(value: u128, width: usize) -> String {
    format!("0x{:0width$x}", value, width = width * 2)
}

pub fn convert(input: &str, to: Endian) -> Result<String, String> {
    let parsed = parse_hex(input)?;
    let value = match to {
        Endian::Big => parsed.value,
        Endian::Little => swap_endian(parsed.value, parsed.width),
    };
    Ok(format_hex(value, parsed.width))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_four_byte_value() {
        let parsed = parse_hex("0x12345678").unwrap();
        assert_eq!(parsed.value, 0x12345678);
        assert_eq!(parsed.width, 4);
    }

    #[test]
    fn parses_underscores_and_prefix() {
        let parsed = parse_hex("0X0000_0e10").unwrap();
        assert_eq!(parsed.value, 0x00000e10);
        assert_eq!(parsed.width, 4);
    }

    #[test]
    fn rejects_odd_digit_count() {
        assert!(parse_hex("0x123").is_err());
    }

    #[test]
    fn rejects_missing_prefix() {
        assert!(parse_hex("1234").is_err());
    }

    #[test]
    fn swaps_four_bytes() {
        assert_eq!(swap_endian(0x12345678, 4), 0x78563412);
    }

    #[test]
    fn swaps_single_byte() {
        assert_eq!(swap_endian(0xab, 1), 0xab);
    }

    #[test]
    fn formats_with_leading_zeroes() {
        assert_eq!(format_hex(0x00000e10, 4), "0x00000e10");
    }

    #[test]
    fn converts_to_little_endian() {
        assert_eq!(convert("0x12345678", Endian::Little).unwrap(), "0x78563412");
    }

    #[test]
    fn converts_to_big_endian_without_swapping() {
        assert_eq!(convert("0x12345678", Endian::Big).unwrap(), "0x12345678");
    }

    #[test]
    fn rejects_value_wider_than_sixteen_bytes() {
        let too_wide = format!("0x{}", "1".repeat(34));
        assert!(parse_hex(&too_wide).is_err());
    }
}
