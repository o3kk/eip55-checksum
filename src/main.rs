mod checksum;
mod keccak;

use std::env;
use std::process::ExitCode;

fn print_help() {
    println!("eip55 address casing");
    println!();
    println!("Usage:");
    println!("  eip55 checksum <address>");
    println!("  eip55 verify <address>");
    println!();
    println!("Addresses may include 0x or 0X.");
}

fn usage() -> ExitCode {
    eprintln!("usage: eip55 <checksum|verify> <address>");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::from(2);
    }
    if args[0] == "-h" || args[0] == "--help" {
        print_help();
        return ExitCode::SUCCESS;
    }
    if args.len() != 2 {
        return usage();
    }

    match args[0].as_str() {
        "checksum" => match checksum::checksum(&args[1]) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(2)
            }
        },
        "verify" => match checksum::is_checksummed(&args[1]) {
            Ok(true) => {
                println!("valid");
                ExitCode::SUCCESS
            }
            Ok(false) => {
                println!("invalid");
                ExitCode::from(1)
            }
            Err(err) => {
                eprintln!("error: {err}");
                ExitCode::from(2)
            }
        },
        _ => usage(),
    }
}
