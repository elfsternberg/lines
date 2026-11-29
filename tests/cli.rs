use assert_cmd::Command;
use rand::distr::{Alphanumeric, SampleString};
use std::ffi::OsStr;
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Test {
    input: &'static str,
    out: &'static str,
}

const PRG: &str = "lines";

const EMPTY: Test = Test {
    input: "tests/inputs/empty.txt",
    out: "tests/expected/empty.txt",
};

const ONELINE: Test = Test {
    input: "tests/inputs/one.txt",
    out: "tests/expected/one.txt",
};

const LONGER: Test = Test {
    input: "tests/inputs/two.txt",
    out: "tests/expected/two.txt",
};

fn gen_bad_file() -> String {
    loop {
        // Note: This is the rand 0.10+ version of the five-line sampler string in the textbook. It
        // also eliminates needing to import the extension trait and a whole bunch of other things.
        let filename: String = Alphanumeric.sample_string(&mut rand::rng(), 7);
        if fs::metadata(&filename).is_err() {
            return filename;
        }
    }
}

// Helper function
fn run(test: &Test, args: &[&str]) -> TestResult {
    let expected = fs::read_to_string(test.out)?;
    Command::cargo_bin(PRG)?
        .arg(test.input)
        .args(args)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

fn run_stdin(test: &Test, args: &[&str]) -> TestResult {
    let input = fs::read_to_string(test.input)?;
    let expected = fs::read_to_string(test.out)?;
    Command::cargo_bin(PRG)?
        .args(args)
        .write_stdin(input)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

#[test]
fn empty() -> TestResult {
    run(&EMPTY, &[])
}

#[test]
fn empty_stdin() -> TestResult {
    run_stdin(&EMPTY, &[])
}

// // --------------------------------------------------
// #[test]
// fn one() -> TestResult {
//     run(&ONE)
// }
//
// #[test]
// fn one_count() -> TestResult {
//     run_count(&ONE)
// }
//
// #[test]
// fn one_stdin() -> TestResult {
//     run_stdin(&ONE)
// }
//
// #[test]
// fn one_stdin_count() -> TestResult {
//     run_stdin_count(&ONE)
// }
//
// // --------------------------------------------------
//
// #[test]
// fn two() -> TestResult {
//     run(&TWO)
// }
//
// #[test]
// fn two_count() -> TestResult {
//     run_count(&TWO)
// }
//
// #[test]
// fn two_stdin() -> TestResult {
//     run_stdin(&TWO)
// }
//
// #[test]
// fn two_stdin_count() -> TestResult {
//     run_stdin_count(&TWO)
// }
//
// // --------------------------------------------------
// #[test]
// fn three() -> TestResult {
//     run(&THREE)
// }
//
// #[test]
// fn three_count() -> TestResult {
//     run_count(&THREE)
// }
//
// #[test]
// fn three_stdin() -> TestResult {
//     run_stdin(&THREE)
// }
//
// #[test]
// fn three_stdin_count() -> TestResult {
//     run_stdin_count(&THREE)
// }
// //
// // --------------------------------------------------
// #[test]
// fn skip() -> TestResult {
//     run(&SKIP)
// }
//
// #[test]
// fn skip_count() -> TestResult {
//     run_count(&SKIP)
// }
//
// #[test]
// fn skip_stdin() -> TestResult {
//     run_stdin(&SKIP)
// }
//
// #[test]
// fn skip_stdin_count() -> TestResult {
//     run_stdin_count(&SKIP)
// }
//
