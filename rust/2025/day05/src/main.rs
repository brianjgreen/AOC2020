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

    let mut total_fresh = 0;
    // A Vec of tuples (Min, Max) to store ranges
    let mut fresh_ranges: Vec<(i64, i64)> = Vec::new();

    // 2. Open the file
    let file = File::open(file_path).map_err(|e| {
        eprintln!("Error: Could not open file '{}': {}", file_path, e);
        e
    })?;
    let reader = io::BufReader::new(file);

    // 3. Process lines
    for line_result in reader.lines() {
        let line = line_result?;
        let line = line.trim(); // Remove any trailing whitespace/newlines

        if line.is_empty() {
            continue;
        }

        if line.contains('-') {
            // This is a range: "10-20"
            // Split by '-', parse both parts, and add to the list
            let parts: Vec<&str> = line.split('-').collect();
            if parts.len() == 2 {
                let min: i64 = parts[0].parse().expect("Invalid min range");
                let max: i64 = parts[1].parse().expect("Invalid max range");
                fresh_ranges.push((min, max));
            }
        } else {
            // This is a single number: "15"
            if let Ok(data) = line.parse::<i64>() {
                // Check if the number falls within any of the stored ranges
                for &(min, max) in &fresh_ranges {
                    if data >= min && data <= max {
                        total_fresh += 1;
                        break; // Found a match, stop checking other ranges for this number
                    }
                }
            }
        }
    }

    println!("2025 Day 05 Part 1: {}", total_fresh);
    // println!("2025 Day 05 Part 2: {}", ...);

    Ok(())
}
