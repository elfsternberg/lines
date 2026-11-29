use crate::line_args_parser::parse_line_ranges;
use crate::span::Span;
use clap::Parser;

const CUSTOM_TEMPLATE: &str = "\
{before-help}{name} {version}
{author-with-newline}{about-with-newline}
USAGE:
    {usage}

FLAGS:
{options}

ARGS:
{positionals}

{after-help}";

#[derive(Debug, Parser)]
#[command(
    author = "Elf M. Sternberg <elf.sternberg@gmail.com>",
    version,
    about = "Output the first unique line to the console, regardless of position",
    help_template = CUSTOM_TEMPLATE
)]
pub struct Args {
    #[arg(
        short = 'z',
        long = "nulls",
        help = "Input and output lines are separated by nulls instead of newlines"
    )]
    pub zero: bool,

    #[arg(
        short = 'p',
        long = "perfile",
        help = "Line arguments are per file, not total lines input"
    )]
    pub perfile: bool,

    #[arg(
        short = 'n',
        long = "lines",
        help = "Lines to output: N for one line, N,M for different lines, N:M for range, N+K for a sequence",
        value_parser = parse_line_ranges,
        hide_default_value = true,
        value_delimiter = ',',
        default_value = "1:"
    )]
    pub ranges: Vec<Span>,

    #[arg(
        value_name = "FILE",
        help="Input file(s)",
        num_args = 1..,
        default_values_t = vec![String::from("-")]
    )]
    pub files: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preprocess_args::preprocess_args;
    use std::ffi::{OsStr, OsString};

    fn os_vec<S: AsRef<OsStr>>(args: &[S]) -> Vec<OsString> {
        args.iter().map(|s| s.as_ref().to_os_string()).collect()
    }

    #[test]
    fn defaults() {
        let config = Args::parse_from(os_vec(&[""]));
        assert!(!config.zero);
        assert!(!config.perfile);
        assert_eq!(config.files, vec!["-"]);
        assert_eq!(
            config.ranges,
            vec!(Span {
                start: 1,
                end: None
            })
        );
    }

    #[test]
    fn nulls() {
        let config = Args::parse_from(os_vec(&["", "-z"]));
        assert!(config.zero);
        assert!(!config.perfile);
        assert_eq!(config.files, vec!["-"]);
        assert_eq!(
            config.ranges,
            vec!(Span {
                start: 1,
                end: None
            })
        );
    }

    #[test]
    fn simple_lines() {
        let config = Args::parse_from(os_vec(&["", "-n", "4"]));
        assert_eq!(
            config.ranges,
            vec!(Span {
                start: 4,
                end: Some(4)
            })
        );
    }

    #[test]
    fn deprecated_lines() {
        let config = Args::parse_from(os_vec(&["", "-4"]));
        assert_eq!(
            config.ranges,
            vec!(Span {
                start: 4,
                end: Some(4)
            })
        );
    }
}
