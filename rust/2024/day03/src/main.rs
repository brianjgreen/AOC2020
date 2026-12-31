use regex::Regex;
use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

/// Reads file lines into a Vec of Strings
fn read_file_lines(filename: &str) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();

    for line in reader.lines() {
        lines.push(line?);
    }

    Ok(lines)
}

fn get_all_mul_instr(filename: &str) -> io::Result<()> {
    let lines = read_file_lines(filename)?;

    let mut total: i32 = 0;
    let mut p2_total: i32 = 0;

    // Regex for Part 1: Matches 'mul(number,number)' and captures the numbers in groups 1 and 2
    let re_p1 = Regex::new(r"mul\((\d+),(\d+)\)").unwrap();

    // Regex for Part 2: Matches 'do()', 'don't()', or 'mul(number,number)'
    // If it's a mul, it captures the numbers in groups 1 and 2
    let re_p2 = Regex::new(r"do\(\)|don't\(\)|mul\((\d+),(\d+)\)").unwrap();

    // --- Part 1 ---
    for line in &lines {
        // captures_iter finds all non-overlapping matches
        for cap in re_p1.captures_iter(line) {
            // cap[1] is the first (\d+), cap[2] is the second (\d+)
            let v1: i32 = cap[1].parse().unwrap();
            let v2: i32 = cap[2].parse().unwrap();
            total += v1 * v2;
        }
    }
    println!("{} total: {}", filename, total);

    // --- Part 2 ---
    let mut enable_mul = true;
    for line in &lines {
        for cap in re_p2.captures_iter(line) {
            // cap.get(0) is the entire matched string (e.g., "do()" or "mul(1,2)")
            let matched_text = cap.get(0).unwrap().as_str();

            if matched_text == "do()" {
                enable_mul = true;
            } else if matched_text == "don't()" {
                enable_mul = false;
            } else if enable_mul {
                // It's a 'mul' instruction and we are enabled
                // We check if the capture groups for the numbers exist
                if let (Some(g1), Some(g2)) = (cap.get(1), cap.get(2)) {
                    let v1: i32 = g1.as_str().parse().unwrap();
                    let v2: i32 = g2.as_str().parse().unwrap();
                    p2_total += v1 * v2;
                }
            }
        }
    }
    println!("{} P2 total: {}", filename, p2_total);

    Ok(())
}

fn main() {
    // 1. Collect command line arguments
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Error: No file path provided.");
        eprintln!("Usage: cargo run -- <file_path>");
        std::process::exit(1);
    }

    // 2. Process every file passed in via command line
    for filename in &args[1..] {
        if let Err(e) = get_all_mul_instr(filename) {
            eprintln!("Error processing {}: {}", filename, e);
        }
    }
}
