use std::io::{BufRead, BufReader};

use clap::Parser;

#[derive(Parser)]
struct Cli {
    pattern: String,
    path: std::path::PathBuf,
}

fn main() {
    // let pattern = std::env::args().nth(0).expect("should provide a pattern");
    // let path = std::env::args().nth(1).expect("should provide a path");

    // println!("pattern: {:?}, path: {:?}", pattern, path);

    let args = Cli::parse();
    // println!("pattern: {:?}, path: {:?}", args.pattern, args.path);

    // let content = std::fs::read_to_string(&args.path).expect("Cannot find/read file");
    // for line in content.lines() {
    //     if line.contains(&args.pattern) {
    //         println!("{}", line);
    //     }
    // }

    //* A More optimized version (avoids reading large files into memory and can read files line by line into the buffer)
    // let file = std::fs::File::open(&args.path)?;
    // let file = std::fs::File::open(&args.path).expect("Cannot find file");

    let result = std::fs::File::open(&args.path);
    match result {
        Ok(file) => use_file(file, &args.pattern),
        Err(err) => println!("Error occurred ({}) while finding the file", err),
    }
}

fn use_file(file: std::fs::File, pattern: &String) {
    let mut reader = BufReader::new(file);
    let mut line = String::new();
    loop {
        let len = reader.read_line(&mut line).expect("Cannot read file");
        if len == 0 {
            println!("Line read length = 0");
            break;
        }
        if line.contains(pattern) {
            println!("{}", line);
            break;
        }
        line.clear();
    }
}
