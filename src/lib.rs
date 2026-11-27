pub mod line_args_parser;

/*
use args::Args;
use first::First;

use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

use unicase::UniCase;

type FuqResult<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Copy)]
pub struct Flags {
    case_insensitive: bool,
    lines: bool,
    perfile: bool,
}

pub fn open(filename: &str) -> FuqResult<Box<dyn BufRead>> {
    Ok(match filename {
        "-" => Box::new(BufReader::new(io::stdin())),
        _ => Box::new(BufReader::new(File::open(filename)?)),
    })
}

struct FirstUnique {
    record: First,
    flags: Flags,
    lines: usize,
}

#[derive(PartialEq, Eq)]
enum ReadState {
    More,
    Done,
}

impl FirstUnique {
    pub fn new(flags: &Flags, record: First) -> Self {
        FirstUnique {
            record,
            flags: flags.to_owned(),
            lines: 0,
        }
    }

    pub fn run(&mut self, mut reader: impl BufRead) -> FuqResult<()> {
        if self.flags.perfile {
            self.lines = 0;
        }

        let mut linebuf = Vec::with_capacity(1024);
        if Self::read_line(&mut reader, &mut linebuf)? == ReadState::Done {
            return Ok(());
        }
        let stdout = io::stdout();
        let mut writer = stdout.lock();

        loop {
            self.lines += 1;
            let first = if self.flags.case_insensitive {
                // https://doc.rust-lang.org/std/str/struct.Utf8Chunks.html: Convert what can be
                // converted, and keep any non-Unicode as bytes. Expensive, but you pay for
                // what you get.
                let mut folded = Vec::with_capacity(linebuf.len());
                for chunk in linebuf.utf8_chunks() {
                    folded
                        .extend_from_slice(UniCase::new(chunk.valid()).to_folded_case().as_bytes());
                    folded.extend_from_slice(chunk.invalid());
                }
                self.record.first(&folded)
            } else {
                self.record.first(&linebuf)
            };

            if first {
                if self.flags.lines {
                    print!("{:>4} ", self.lines);
                }
                Self::write_line(&mut writer, &linebuf)?;
            }

            match Self::read_line(&mut reader, &mut linebuf)? {
                ReadState::More => {}
                ReadState::Done => break,
            }
        }
        Ok(())
    }

    fn write_line(writer: &mut impl Write, buffer: &[u8]) -> FuqResult<()> {
        let mut line_out = Vec::with_capacity(1024);
        line_out.extend_from_slice(buffer);
        line_out.push(b'\n');
        writer.write_all(&line_out)?;
        Ok(())
    }

    fn read_line(reader: &mut impl BufRead, buffer: &mut Vec<u8>) -> FuqResult<ReadState> {
        buffer.clear();
        let bytes_read = reader.read_until(b'\n', buffer)?;
        if bytes_read == 0 {
            return Ok(ReadState::Done);
        }
        let _ = buffer.pop_if(|last| *last == b'\n');
        Ok(ReadState::More)
    }
}

pub fn run(args: Args) -> FuqResult<()> {
    let flags = Flags {
        case_insensitive: args.ignorecase,
        lines: args.lines,
        perfile: args.perfile,
    };

    let hasher = First::new(args.use128);
    let mut first_unique = FirstUnique::new(&flags, hasher);

    if args.files.is_empty() {
        let mut filehandle = Box::new(BufReader::new(io::stdin()));
        first_unique.run(&mut filehandle)?;
    } else {
        for filename in args.files {
            let filehandle = open(&filename)?;
            first_unique.run(filehandle)?;
        }
    }
    Ok(())
}
*/
