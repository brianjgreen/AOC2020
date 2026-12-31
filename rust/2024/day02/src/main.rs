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

/// Checks if a sequence of numbers is "safe" (Equivalent to isSafe in Go)
fn is_safe(nums: &[i32]) -> bool {
    if nums.is_empty() {
        return true;
    }

    let mut first_num = true;
    let mut safe = true;
    let mut dir_known = false;
    let mut dir_forward = true;
    let mut prev_num = 0;

    for &value in nums {
        if first_num {
            first_num = false;
            prev_num = value;
        } else {
            if !dir_known {
                dir_known = true;
                if value > prev_num {
                    dir_forward = true;
                } else if value < prev_num {
                    dir_forward = false;
                } else {
                    // values are equal
                    safe = false;
                    break;
                }
            }

            // Note: In your Go code, this check is NOT in an 'else' block.
            // It runs immediately after dir_known is set.
            if dir_forward {
                if value <= prev_num || (value - prev_num) > 3 {
                    safe = false;
                    break;
                }
            } else {
                // dir_forward is false (decreasing)
                if value >= prev_num || (prev_num - value) > 3 {
                    safe = false;
                    break;
                }
            }
            prev_num = value;
        }
    }

    safe
}

/// Counts safe sequences (Equivalent to howManySafe in Go)
fn how_many_safe(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let mut total = 0;

    for line in lines {
        // Split by whitespace and parse to i32
        let nums: Vec<i32> = line
            .split_whitespace()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();

        if is_safe(&nums) {
            total += 1;
        }
    }

    println!("{} total: {}", filename, total);
}

/// Counts sequences that become safe by removing one element (Equivalent to howManyTolerantSafe in Go)
fn how_many_tolerant_safe(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let mut total = 0;

    for line in lines {
        let nums: Vec<i32> = line
            .split_whitespace()
            .filter_map(|s| s.parse::<i32>().ok())
            .collect();

        if is_safe(&nums) {
            total += 1;
        } else {
            // Try removing one element at a time
            'outer: for i in 0..nums.len() {
                let mut tol_nums = Vec::with_capacity(nums.len() - 1);
                for j in 0..nums.len() {
                    if i != j {
                        tol_nums.push(nums[j]);
                    }
                }

                if is_safe(&tol_nums) {
                    total += 1;
                    break 'outer; // Found a way to make it safe, move to next line
                }
            }
        }
    }

    println!("{} P2 total: {}", filename, total);
}

fn main() {
    // 1. Collect command line arguments
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Error: No file path provided.");
        eprintln!("Usage: cargo run -- <file_path>");
        process::exit(1);
    }

    // The user provides the file path via command line
    let file_path = &args[1];

    // 2. Run the logic
    how_many_safe(file_path);
    how_many_tolerant_safe(file_path);
}
