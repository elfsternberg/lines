use clap::Parser;
use lines::args::Args;
use lines::preprocess_args::preprocess_args;

fn main() {
    let raw_args = std::env::args_os();
    let clean_args = preprocess_args(raw_args);

    let config = Args::parse_from(clean_args);
    if let Err(e) = lines::run(config) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
