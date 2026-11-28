pub mod args;
pub mod erange;
pub mod line_args_parser;
use args::Args;

use crate::erange::ERange;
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
    ranges: &'a Vec<ERange<usize>>,
    line_separator: u8,
}

#[derive(PartialEq, Eq)]
enum ReadState {
    More,
    Done,
}

impl<'a> Lines<'a> {
    pub fn new(ranges: &'a Vec<ERange<usize>>, nulls: bool) -> Self {
        let line_separator = if nulls { b'\0' } else { b'\n' };
        Lines {
            ranges,
            line_separator,
        }
    }

    pub fn run(&mut self, mut reader: impl BufRead) -> LinesResult<()> {
        let mut line: usize = 0;
        let mut linebuf = Vec::with_capacity(1024);
        if Self::read_line(&mut reader, &mut linebuf)? == ReadState::Done {
            return Ok(());
        }
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        loop {
            line += 1;
            if self.ranges.iter().any(|x| x.contains(&line)) {
                self.write_line(&mut writer, &linebuf)?;
            }

            match Self::read_line(&mut reader, &mut linebuf)? {
                ReadState::More => {}
                ReadState::Done => break,
            }
        }
        Ok(())
    }

    fn write_line(&self, writer: &mut impl Write, buffer: &[u8]) -> LinesResult<()> {
        let mut line_out = Vec::with_capacity(1024);
        line_out.extend_from_slice(buffer);
        line_out.push(self.line_separator);
        writer.write_all(&line_out)?;
        Ok(())
    }

    fn read_line(reader: &mut impl BufRead, buffer: &mut Vec<u8>) -> LinesResult<ReadState> {
        buffer.clear();
        let bytes_read = reader.read_until(b'\n', buffer)?;
        if bytes_read == 0 {
            return Ok(ReadState::Done);
        }
        let _ = buffer.pop_if(|last| *last == b'\n');
        Ok(ReadState::More)
    }
}

pub fn run(args: Args) -> LinesResult<()> {
    let mut ranges = args.ranges;
    ranges.sort();

    let mut lines = Lines::new(&ranges, args.zero);

    for filename in args.files {
        let mut filehandle = if filename == "-" {
            Box::new(BufReader::new(io::stdin()))
        } else {
            open(&filename)?
        };
        lines.run(&mut filehandle)?;
    }
    Ok(())
}
