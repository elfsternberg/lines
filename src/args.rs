use crate::line_args_parser::parse_line_ranges;
use clap::Parser;
use std::range::{Range, RangeFrom};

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
    version = "0.0.1",
    about = "Output the first unique line to the console, regardless of position",
    help_template = CUSTOM_TEMPLATE
)]
pub struct Args {
    #[arg(
        short = 'z',
        long = "nulls",
        help = "Separate output lines with nulls instead of newlines"
    )]
    pub zero: bool,

    /// Lines to print: -N, -N,M, -N:M, -N+K (comma-separated)
    #[arg(
        allow_hyphen_values = true,
        required = true,
        value_parser = parse_line_ranges,
        help = "Lines to output: -N for one line, -N,M for different lines, -N:M for a range, -N+K for a sequence",
    )]
    pub ranges: ::std::vec::Vec<Range<usize>>,

    #[arg(
        value_name = "FILE",
        help="Input file(s)",
        num_args = 1..,
        default_values_t = vec![String::from("-")]
    )]
    pub files: Vec<String>,
}
