use std::io::{stdin, stdout, Write, BufRead};
use std::path::Path;
use ypbank_tools::{compare};

fn main() {
    println!("====yp-bank CLI Tools====");
    println!("Commands:");
    println!("  compare <file_a> <file_b>");
    loop {
        print!("> ");
        stdout().flush().unwrap();

        let mut input = String::new();
        if stdin().lock().read_line(&mut input).unwrap() == 0 {
            break;
        }

        let args: Vec<&str> = input
            .trim()
            .split_whitespace()
            .map(|s| s.trim_matches('"'))
            .collect();
        if args.is_empty() {
            continue;
        }
        if args.len() < 3 {
            panic!("not enough arguments");
        }
        let src_path = Path::new(args[1]);
        let dest_path = Path::new(args[2]);
        match args[0] {
            "compare" => match compare(src_path, dest_path) {
                Err(e) => eprintln!("Compare error: {}", e),
                _ => println!("File equals."),
            },
            _ => eprintln!("Unknown convert command: {}", args[0]),
        }
        break;
    }
}