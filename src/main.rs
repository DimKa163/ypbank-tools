use std::error::Error;
use std::fs::File;
use std::io::{BufRead, Write, stdin, stdout};
use ypbank_tools::format::{Reader, Writer};
use ypbank_tools::model::Transaction;
use ypbank_tools::{bin_format, csv_format, text_format};

fn main() {
    println!("====yp-bank CLI Tools====");
    println!("Commands:");
    println!("  convert <source> <destination> <from> <to>");

    loop {
        print!("> ");
        stdout().flush().unwrap();

        // let mut input = String::from(
        //     "convert \"D:\\ypbank\\account_100000.txt\" \"D:\\ypbank\\account_100000.bin\" text bin",
        // );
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
        match args[0] {
            "convert" => {
                let source = File::open(args[1]).unwrap();
                let destination = File::create(args[2]).unwrap();
                let mut reader = create_reader(args[3], source).unwrap();
                let mut writer = create_writer(args[4], destination).unwrap();
                let t = reader.read_all().unwrap();
                writer.write_all(t.as_slice()).unwrap();
            }
            _ => eprintln!("Unknown convert command: {}", args[0]),
        }
        break;
    }
}

fn create_reader(src: &str, file: File) -> Result<Box<dyn Reader<Transaction>>, Box<dyn Error>> {
    match src {
        "bin" => Ok(Box::new(bin_format::BinaryReader::new(file))),
        "text" => Ok(Box::new(text_format::TextReader::new(file))),
        "csv" => Ok(Box::new(csv_format::CsvReader::new(file))),
        _ => Err("Unknown source format".into()),
    }
}

fn create_writer(dest: &str, file: File) -> Result<Box<dyn Writer<Transaction>>, Box<dyn Error>> {
    match dest {
        "bin" => Ok(Box::new(bin_format::BinaryWriter::new(file))),
        "text" => Ok(Box::new(text_format::BatchTextWriter::new(file))),
        "csv" => Ok(Box::new(csv_format::CsvWriter::new(file))),
        _ => Err("Unknown destination format".into()),
    }
}
