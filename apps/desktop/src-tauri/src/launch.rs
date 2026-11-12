use std::ffi::OsStr;

/// Arguments exclude the executable, both locally and in forwarded launches.
pub fn background_requested(args: &[impl AsRef<OsStr>]) -> Result<bool, &'static str> {
    let flag = OsStr::new("--background");
    if matches!(args, [arg] if arg.as_ref() == flag) {
        Ok(true)
    } else if args.iter().any(|arg| arg.as_ref() == flag) {
        Err("Use --background without other desktop arguments")
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_arguments_do_not_fall_back_to_a_visible_launch() {
        assert_eq!(background_requested(&["--background"]), Ok(true));
        let no_arguments: &[&str] = &[];
        assert_eq!(background_requested(no_arguments), Ok(false));
        assert_eq!(
            background_requested(&["--validate-companion", "report.json"]),
            Ok(false)
        );
        assert!(background_requested(&["--background", "--artifact-info"]).is_err());
        assert!(background_requested(&["--background", "--background"]).is_err());
    }
}
