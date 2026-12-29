use std::env;
use std::io::ErrorKind;
use std::process::{Command, ExitStatus};

#[derive(Debug)]
struct ExecutionReport {
    status: ExitStatus,
    stdout: String,
    stderr: String,
}

#[derive(Debug)]
enum ExecutorError {
    NoCommandProvided,
    CommandNotFound(String),
    IoError(std::io::Error),
}

fn run_command(program: &str, args: &[String]) -> Result<ExecutionReport, ExecutorError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|err| match err.kind() {
            ErrorKind::NotFound => ExecutorError::CommandNotFound(program.to_string()),
            _ => ExecutorError::IoError(err),
        })?;

    Ok(ExecutionReport {
        status: output.status,
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn parse_and_execute() -> Result<i32, ExecutorError> {
    let mut args = env::args().skip(1);
    let program = args.next().ok_or(ExecutorError::NoCommandProvided)?;
    let cmd_args: Vec<String> = args.collect();

    let report = run_command(&program, &cmd_args)?;
    println!("=== Exit Status: {} ===", report.status);
    if !report.stdout.is_empty() {
        println!("--- STDOUT ---\n{}", report.stdout.trim_end());
    }
    if !report.stderr.is_empty() {
        eprintln!("--- STDERR ---\n{}", report.stderr.trim_end());
    }
    Ok(report.status.code().unwrap_or(1))
}

fn main() {
    match parse_and_execute() {
        Ok(exit_code) => std::process::exit(exit_code),
        Err(ExecutorError::NoCommandProvided) => {
            eprintln!("Usage: cargo run -- <command> [args...]");
            std::process::exit(2);
        }
        Err(ExecutorError::CommandNotFound(cmd)) => {
            eprintln!("Error: Executable '{}' not found in PATH.", cmd);
            std::process::exit(127);
        }
        Err(ExecutorError::IoError(err)) => {
            eprintln!("OS Execution Error: {}", err);
            std::process::exit(1);
        }
    }
}
