pub mod args;
pub mod line_args_parser;
pub mod preprocess_args;
pub mod span;

use args::Args;

use crate::span::Span;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

type LinesResult<T> = Result<T, Box<dyn Error>>;

pub fn open(filename: &str) -> LinesResult<Box<dyn BufRead>> {
    Ok(match filename {
        "-" => Box::new(BufReader::new(io::stdin())),
        _ => Box::new(BufReader::new(File::open(filename)?)),
    })
}

struct Lines<'a> {
    ranges: &'a Vec<Span>,
    line_separator: u8,
    reset: bool,
    line: usize,
}

#[derive(PartialEq, Eq)]
enum ReadState {
    More,
    Done,
}

impl<'a> Lines<'a> {
    pub fn new(ranges: &'a Vec<Span>, nulls: bool, reset: bool) -> Self {
        let line_separator = if nulls { b'\0' } else { b'\n' };
        Lines {
            ranges,
            line_separator,
            reset,
            line: 0,
        }
    }

    pub fn run(&mut self, mut reader: impl BufRead) -> LinesResult<()> {
        if self.reset {
            self.line = 0;
        }
        let maxline = self.maxline();
        let mut linebuf = Vec::with_capacity(1024);
        if self.read_line(&mut reader, &mut linebuf)? == ReadState::Done {
            return Ok(());
        }
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        loop {
            self.line += 1;

            // Terminate early if there are no more requests for lines beyond this point.
            if let Some(m) = maxline && self.line > m {
                break;
            }

            if self.ranges.iter().any(|x| x.contains(self.line)) {
                self.write_line(&mut writer, &linebuf)?;
            }

            match self.read_line(&mut reader, &mut linebuf)? {
                ReadState::More => {}
                ReadState::Done => break,
            }
        }
        Ok(())
    }

    fn maxline(&self) -> Option<usize> {
        if self.ranges.iter().any(|i| i.end.is_none()) {
            return None;
        }

        // We know this is safe because we've already determined there are no `None`s in there.
        Some(self.ranges.iter().map(|i| i.end.unwrap()).max().unwrap())
    }

    fn write_line(&self, writer: &mut impl Write, buffer: &[u8]) -> LinesResult<()> {
        writer.write_all(buffer)?;
        writer.write_all(&[self.line_separator])?;
        Ok(())
    }

    fn read_line(&self, reader: &mut impl BufRead, buffer: &mut Vec<u8>) -> LinesResult<ReadState> {
        buffer.clear();
        let bytes_read = reader.read_until(self.line_separator, buffer)?;
        if bytes_read == 0 {
            return Ok(ReadState::Done);
        }
        let _ = buffer.pop_if(|last| *last == self.line_separator);
        Ok(ReadState::More)
    }
}

pub fn run(args: Args) -> LinesResult<()> {
    let mut ranges = args.ranges;
    ranges.sort();

    let mut lines = Lines::new(&ranges, args.zero, args.perfile);

    for filename in args.files {
        let mut filehandle = match open(&filename) {
            Ok(handle) => handle,
            Err(_) => {
                eprintln!("Could not open {} for reading", filename);
                continue;
            }
        };
        lines.run(&mut filehandle)?;
    }
    Ok(())
}
