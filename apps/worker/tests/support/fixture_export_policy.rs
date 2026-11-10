//! Optional fixture switches are data; only exact `1` enables extra export.
use std::ffi::OsStr;

pub fn enabled(value: Option<&OsStr>) -> Result<bool, &'static str> {
    match value {
        None => Ok(false),
        Some(value) if value.is_empty() => Ok(false),
        Some(value) if value == "1" => Ok(true),
        _ => Err("Fixture export switch must be absent, empty or exactly 1"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn absent_and_windows_empty_value_disable_optional_export() {
        assert_eq!(enabled(None), Ok(false));
        assert_eq!(enabled(Some(OsStr::new(""))), Ok(false));
        assert_eq!(enabled(Some(OsStr::new("1"))), Ok(true));
    }
    #[test]
    fn malformed_nonempty_switch_never_enables_export() {
        for raw in ["0", "true", " 1", "1 ", "01", "2"] {
            assert!(enabled(Some(OsStr::new(raw))).is_err(), "{raw}");
        }
    }
}
