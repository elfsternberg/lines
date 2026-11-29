use std::ffi::OsString;

/// Converts arguments of form `-1,4` to `-n 1,4`, to support laziness, mostly.
pub fn preprocess_args(raw_args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut result = Vec::new();
    for arg in raw_args {
        if let Some(s) = arg.to_str() {
            let mut cs = s.chars();
            if s.starts_with('-') && cs.nth(1).unwrap_or('-').is_ascii_digit() {
                result.push(OsString::from("-n"));
                result.push(OsString::from(s[1..].to_owned()));
                continue;
            }
            result.push(arg)
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    fn os_vec<S: AsRef<OsStr>>(args: &[S]) -> Vec<OsString> {
        args.iter().map(|s| s.as_ref().to_os_string()).collect()
    }

    #[test]
    pub fn empty_args() {
        assert_eq!(preprocess_args(os_vec(&[""])), os_vec(&[""]));
    }

    #[test]
    pub fn basic_args() {
        assert_eq!(
            preprocess_args(os_vec(&["", "-n", "4"])),
            os_vec(&["", "-n", "4"])
        );
    }

    #[test]
    pub fn converted_args() {
        assert_eq!(
            preprocess_args(os_vec(&["", "-4"])),
            os_vec(&["", "-n", "4"])
        );
    }
}
