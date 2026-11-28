use clap::Parser;
use lines::args::Args;

fn main() {
    let config = Args::parse();
    if let Err(e) = lines::run(config) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
