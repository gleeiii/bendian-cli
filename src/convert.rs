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
