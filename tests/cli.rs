use assert_cmd::Command;
use rand::distr::{Alphanumeric, SampleString};
use std::fs;

type TestResult = Result<(), Box<dyn std::error::Error>>;

struct Test {
    input: String,
    out: String,
}

const PRG: &str = "lines";

fn alpha(expected: &str) -> Test {
    let out = format!("tests/expected/{}", expected);

    Test {
        input: "tests/inputs/alpha.txt".to_string(),
        out,
    }
}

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
    let expected = fs::read_to_string(&test.out)?;
    Command::cargo_bin(PRG)?
        .arg(&test.input)
        .args(args)
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}

fn run_stdin(test: &Test, args: &[&str]) -> TestResult {
    let input = fs::read_to_string(&test.input)?;
    let expected = fs::read_to_string(&test.out)?;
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
    let empty_test: Test = Test {
        input: "tests/inputs/empty.txt".to_string(),
        out: "tests/expected/empty.txt".to_string(),
    };
    run(&empty_test, &[])
}

#[test]
fn empty_stdin() -> TestResult {
    let empty_test: Test = Test {
        input: "tests/inputs/empty.txt".to_string(),
        out: "tests/expected/empty.txt".to_string(),
    };

    run_stdin(&empty_test, &[])
}

#[test]
fn no_args() -> TestResult {
    run(&alpha("all.txt"), &[])
}

#[test]
fn overargs() -> TestResult {
    run(&alpha("overargs.txt"), &["-n", "13+40"])
}

#[test]
fn simple() -> TestResult {
    run(&alpha("simple.txt"), &["-n", "6", "-n", "15"])
}

#[test]
fn deprecated_simple() -> TestResult {
    run(&alpha("simple.txt"), &["-6", "-15"])
}

#[test]
fn deprecated_pair() -> TestResult {
    run(&alpha("simple.txt"), &["-6,15"])
}

#[test]
fn no_args_stdin() -> TestResult {
    run_stdin(&alpha("all.txt"), &[])
}

#[test]
fn overargs_stdin() -> TestResult {
    run_stdin(&alpha("overargs.txt"), &["-n", "13+40"])
}

#[test]
fn simple_stdin() -> TestResult {
    run_stdin(&alpha("simple.txt"), &["-n", "6", "-n", "15"])
}

#[test]
fn deprecated_simple_stdin() -> TestResult {
    run_stdin(&alpha("simple.txt"), &["-6", "-15"])
}

#[test]
fn deprecated_pair_stdin() -> TestResult {
    run_stdin(&alpha("simple.txt"), &["-6,15"])
}

#[test]
fn sequence() -> TestResult {
    run(&alpha("sample.txt"), &["-n", "3:6"])
}

#[test]
fn range() -> TestResult {
    run(&alpha("sample.txt"), &["-n", "3+3"])
}

#[test]
fn deprecated_sequence() -> TestResult {
    run(&alpha("sample.txt"), &["-3:6"])
}

#[test]
fn deprecated_range() -> TestResult {
    run(&alpha("sample.txt"), &["-n3+3"])
}

#[test]
fn sequence_stdin() -> TestResult {
    run(&alpha("sample.txt"), &["-n", "3:6"])
}

#[test]
fn range_stdin() -> TestResult {
    run(&alpha("sample.txt"), &["-n", "3+3"])
}

#[test]
fn deprecated_sequence_stdin() -> TestResult {
    run(&alpha("sample.txt"), &["-3:6"])
}

#[test]
fn deprecated_range_stdin() -> TestResult {
    run(&alpha("sample.txt"), &["-3+3"])
}

#[test]
fn perfile() -> TestResult {
    let expected = fs::read_to_string("tests/expected/perfile.txt")?;
    Command::cargo_bin(PRG)?
        .args([
            "-p",
            "-4",
            "tests/inputs/alpha.txt",
            "tests/inputs/alpha.txt",
            "tests/inputs/alpha.txt",
            "tests/inputs/alpha.txt",
        ])
        .assert()
        .success()
        .stdout(expected);
    Ok(())
}
