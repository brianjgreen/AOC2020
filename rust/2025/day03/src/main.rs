use std::env; // Added for command line arguments
use std::fs::File;
use std::io::{self, BufRead};
use std::process;

fn main() -> io::Result<()> {
    // 1. Collect command line arguments
    // args() returns an iterator where index 0 is the program name, 
    // and index 1 is the first argument.
    let args: Vec<String> = env::args().collect();

    // 2. Check if the user provided the file path
    if args.len() < 2 {
        eprintln!("Error: No file path provided.");
        eprintln!("Usage: cargo run -- <file_path>");
        // Exit with a non-zero error code
        process::exit(1);
    }

    // The file path is the first argument provided by the user
    let file_path = &args[1];

    let mut sum_of_largest = 0;

    // Open the file
    // Using the file_path variable from the argument
    let file = File::open(file_path).map_err(|e| {
        eprintln!("Error: Could not open file '{}': {}", file_path, e);
        e
    })?;
    
    let reader = io::BufReader::new(file);

    for line_result in reader.lines() {
        let line = line_result?;
        let bytes = line.as_bytes();
        let mut largest_num = 0;

        let len = bytes.len();
        for i in 0..len {
            if !bytes[i].is_ascii_digit() { continue; }
            
            for j in (i + 1)..len {
                if !bytes[j].is_ascii_digit() { continue; }

                let tens = (bytes[i] - b'0') as i32;
                let ones = (bytes[j] - b'0') as i32;
                let num = (tens * 10) + ones;

                if num > largest_num {
                    largest_num = num;
                }
            }
        }
        sum_of_largest += largest_num;
    }

    println!("2025 Day 03 Part 1: {}", sum_of_largest);

    Ok(())
}
