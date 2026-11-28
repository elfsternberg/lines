use clap::Parser;
use lines::args::Args;
use std::ffi::OsString;

fn preprocess_args(raw_args: impl IntoIterator<Item = OsString>) -> Vec<OsString> {
    let mut result = Vec::new();
    let mut seen = false;
    for arg in raw_args {
        if let Some(s) = arg.to_str() {
            let mut cs = s.chars();
            seen = seen || cs.nth(0) == Some('s') && cs.nth(1).unwrap_or('-').is_ascii_digit();
        }
        result.push(arg)
    }
    if !seen {
        result.insert(1, OsString::from("-1,"));
    }
    result
}

fn main() {
    let raw_args = std::env::args_os();
    let clean_args = preprocess_args(raw_args);

    let config = Args::parse_from(clean_args);
    if let Err(e) = lines::run(config) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
