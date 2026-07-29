use crate::convert::Endian;

pub const USAGE: &str = "Usage: bendian <0xHEX> --to <le|be>\n\nExamples:\n  bendian 0x12345678 --to le\n";

#[derive(Debug, PartialEq, Eq)]
pub struct Args {
    pub input: String,
    pub to: Endian,
}

pub fn parse_args<I>(args: I) -> Result<Args, String>
where
    I: IntoIterator<Item = String>,
{
    let mut input = None;
    let mut to = None;
    let mut iter = args.into_iter();

    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--to" => {
                let value = iter.next().ok_or_else(|| "--to needs le or be".to_string())?;
                to = Some(Endian::parse(&value)?);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option {other}"));
            }
            other => {
                if input.is_some() {
                    return Err("only one input value is accepted".to_string());
                }
                input = Some(other.to_string());
            }
        }
    }

    let input = input.ok_or_else(|| "missing 0xHEX input".to_string())?;
    let to = to.ok_or_else(|| "missing --to le|be".to_string())?;
    Ok(Args { input, to })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn parses_positional_and_endian() {
        let parsed = parse_args(args(&["0x1234", "--to", "le"])).unwrap();
        assert_eq!(parsed.input, "0x1234");
        assert_eq!(parsed.to, Endian::Little);
    }

    #[test]
    fn accepts_long_endian_names() {
        let parsed = parse_args(args(&["0x12", "--to", "big"])).unwrap();
        assert_eq!(parsed.to, Endian::Big);
    }

    #[test]
    fn rejects_missing_to_value() {
        assert!(parse_args(args(&["0x12", "--to"])).is_err());
    }

    #[test]
    fn rejects_missing_input() {
        assert!(parse_args(args(&["--to", "le"])).is_err());
    }

    #[test]
    fn rejects_unknown_option() {
        assert!(parse_args(args(&["0x12", "--from", "be"])).is_err());
    }

    #[test]
    fn rejects_two_inputs() {
        assert!(parse_args(args(&["0x12", "0x34", "--to", "le"])).is_err());
    }
}
