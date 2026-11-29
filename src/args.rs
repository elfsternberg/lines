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
    use crate::preprocess_args::preprocess_args;

    use super::*;

    use std::ffi::{OsStr, OsString};

    fn os_vec<S: AsRef<OsStr>>(args: &[S]) -> Vec<OsString> {
        args.iter().map(|s| s.as_ref().to_os_string()).collect()
    }

    fn sp(start: usize, end: Option<usize>) -> Span {
        Span { start, end }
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
        assert_eq!(config.ranges, vec![sp(1, None)]);
    }

    #[test]
    fn simple_lines() {
        let config = Args::parse_from(os_vec(&["", "-n", "4"]));
        assert_eq!(config.ranges, vec![sp(4, Some(4))]);
    }

    #[test]
    fn deprecated_lines() {
        let config = Args::parse_from(preprocess_args(os_vec(&["", "-4"])));
        assert_eq!(config.ranges, vec![sp(4, Some(4))]);
    }

    #[test]
    fn deprecated_pair() {
        let config = Args::parse_from(preprocess_args(os_vec(&["", "-4", "-5"])));
        assert_eq!(config.ranges, vec![sp(4, Some(4)), sp(5, Some(5))]);
    }

    #[test]
    fn deprecated_sequence() {
        let config = Args::parse_from(preprocess_args(os_vec(&["", "-4:8", "-5"])));
        assert_eq!(config.ranges, vec![sp(4, Some(8)), sp(5, Some(5))]);
    }

    #[test]
    fn deprecated_range() {
        let config = Args::parse_from(preprocess_args(os_vec(&["", "-4+8", "-5"])));
        assert_eq!(config.ranges, vec![sp(4, Some(12)), sp(5, Some(5))]);
    }
}
