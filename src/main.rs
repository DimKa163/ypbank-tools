use std::path::Path;
use std::process::ExitCode;
use ypbank_tools::format::Format;
use ypbank_tools::{convert, convert_to_stdout};

const USAGE: &str = "Usage:\n  converter convert <source> <destination>\n  converter convert <source> - --format <txt|csv|bin>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() == 1 && matches!(args[0].as_str(), "--help" | "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }

    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Convert error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    if args.len() < 3 || args[0] != "convert" {
        return Err(USAGE.to_string());
    }
    let src_path = Path::new(&args[1]);
    if args[2] == "-" {
        if args.len() != 5 || args[3] != "--format" {
            return Err(USAGE.to_string());
        }
        let format = match args[4].as_str() {
            "txt" | "text" => Format::Text,
            "csv" => Format::Csv,
            "bin" => Format::Binary,
            other => {
                return Err(format!(
                    "Unsupported stdout format: {other}. Use txt, csv or bin."
                ));
            }
        };
        convert_to_stdout(src_path, format).map_err(|error| error.to_string())
    } else {
        if args.len() != 3 {
            return Err(USAGE.to_string());
        }
        convert(src_path, Path::new(&args[2])).map_err(|error| error.to_string())?;
        println!("Converted: {}", args[1]);
        Ok(())
    }
}
