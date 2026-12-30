use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;

/**
 * Calculates the sum of "invalid" IDs within a given range string (e.g., "10-20").
 * An ID is invalid if the first half of its digits matches the second half.
 */
fn get_num_invalid_ids(range: &str) -> i64 {
    let mut sum_invalid_ids = 0;

    // Split the range by the dash
    let parts: Vec<&str> = range.split('-').collect();
    if parts.len() != 2 {
        return 0;
    }

    // Parse start and end values
    let start = parts[0].trim().parse::<i64>().unwrap_or(0);
    let end = parts[1].trim().parse::<i64>().unwrap_or(0);

    for i in start..=end {
        let num_str = i.to_string();
        let len = num_str.len();
        
        // Only even-length numbers can have matching halves
        if len % 2 == 0 {
            let half = len / 2;
            let first_half = &num_str[..half];
            let second_half = &num_str[half..];

            if first_half == second_half {
                sum_invalid_ids += i;
            }
        }
    }
    sum_invalid_ids
}

fn main() -> Result<(), Box<dyn Error>> {
    // Handle file path via command line argument for consistency
    // To use a hardcoded path: let file_path = "../../data/2025/day02.dat";
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <filename>");
        process::exit(1);
    }
    let file_path = &args[1];

    let mut total_invalid_ids = 0;

    // Open and read file line by line
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    for line_result in reader.lines() {
        let line = line_result?;
        if line.trim().is_empty() {
            continue;
        }

        // Split line by commas to get individual ranges
        let ranges = line.split(',');
        for set in ranges {
            total_invalid_ids += get_num_invalid_ids(set);
        }
    }

    println!("2025 Day 02 Part 1: {}", total_invalid_ids);

    Ok(())
}
