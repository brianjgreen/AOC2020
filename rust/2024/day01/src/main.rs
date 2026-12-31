use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::process;

/// Reads file lines into a Vec of Strings (Equivalent to readFileLines in Go)
fn read_file_lines(filename: &str) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();

    for line in reader.lines() {
        lines.push(line?);
    }

    Ok(lines)
}

/// Performs the AoC Day 1 logic (Equivalent to sortDiff in Go)
fn sort_diff(filename: &str) -> io::Result<()> {
    let lines = read_file_lines(filename)?;

    let mut total_diff: i32 = 0;
    let mut p2_total: i32 = 0;

    let mut left: Vec<i32> = Vec::new();
    let mut right: Vec<i32> = Vec::new();

    // 1. Parse the lines
    for line in lines {
        let nums: Vec<i32> = line
            .split_whitespace()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();

        if nums.len() >= 2 {
            left.push(nums[0]);
            right.push(nums[1]);
        }
    }

    // 2. Sort both vectors (Equivalent to sort.Ints in Go)
    left.sort();
    right.sort();

    // 3. Part 1: Calculate absolute differences
    // We use .iter().zip() to iterate over both lists simultaneously
    for (l, r) in left.iter().zip(right.iter()) {
        total_diff += (l - r).abs();
    }

    // 4. Part 2: Calculate similarity (Equivalent to the nested loop in Go)
    for &num in &left {
        let mut sim = 0;
        for &freq in &right {
            if freq == num {
                sim += 1;
            }
        }
        p2_total += num * sim;
    }

    println!("{} Total = {}", filename, total_diff);
    println!("{} P2 Total = {}", filename, p2_total);

    Ok(())
}

fn main() {
    // Collect command line arguments
    // args[0] is the program name, args[1..] are the files
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Error: No file paths provided.");
        eprintln!("Usage: cargo run -- <file1> <file2> ...");
        process::exit(1);
    }

    // Iterate through every file provided in the command line
    for filename in &args[1..] {
        if let Err(e) = sort_diff(filename) {
            eprintln!("Error processing {}: {}", filename, e);
        }
    }
}
