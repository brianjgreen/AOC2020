use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::process;

fn main() -> io::Result<()> {
    // 1. Handle Command Line Arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: No file path provided.");
        eprintln!("Usage: cargo run -- <file_path>");
        process::exit(1);
    }
    let file_path = &args[1];

    let mut total_sum: i64 = 0;
    let mut addition: Vec<i64> = Vec::new();
    let mut multiplication: Vec<i64> = Vec::new();
    let mut first_line = true;

    // 2. Open the file
    let file = File::open(file_path).map_err(|e| {
        eprintln!("Error: Could not open file '{}': {}", file_path, e);
        e
    })?;
    let reader = io::BufReader::new(file);

    // 3. Process lines
    for line_result in reader.lines() {
        let line = line_result?;
        if line.trim().is_empty() {
            continue;
        }

        let mut data: Vec<i64> = Vec::new();
        // split_whitespace handles multiple spaces and RemoveEmptyEntries equivalent
        let string_array: Vec<&str> = line.split_whitespace().collect();

        if line.contains('*') {
            // Logic for lines containing '*'
            // This replicates the C# 'foreach' with an incrementing index 'i'
            for (i, &oper) in string_array.iter().enumerate() {
                if oper == "*" {
                    // Note: This will panic if i >= multiplication.len(), 
                    // matching C# IndexOutOfRangeException
                    total_sum += multiplication[i];
                } else {
                    total_sum += addition[i];
                }
            }
            // 'data' remains empty here, so addition/multiplication lists 
            // won't be updated by this line, matching the C# logic.
        } else {
            // Logic for lines containing only numbers
            for s in &string_array {
                if let Ok(num) = s.parse::<i64>() {
                    data.push(num);
                }
            }
        }

        // 4. Update addition/multiplication lists
        if first_line {
            first_line = false;
            for &num in &data {
                addition.push(num);
                multiplication.push(num);
            }
        } else {
            // Update existing sums and products
            for (i, &num) in data.iter().enumerate() {
                // This will panic if i >= addition.len(), 
                // matching C# IndexOutOfRangeException
                addition[i] += num;
                multiplication[i] *= num;
            }
        }
    }

    println!("2025 Day 06 Part 1: {}", total_sum);
    // println!("2025 Day 06 Part 2: {}", ...);

    Ok(())
}
