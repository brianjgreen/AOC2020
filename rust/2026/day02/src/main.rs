use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::process; // This fixes E0433

#[derive(Debug, PartialEq)]
struct DayResults {
    part1: i32,
    part2: i32,
}

/**
 * HELPER: Calculates total distance for a given string of instructions.
 */
fn calculate_total_distance(raw_instructions: &str) -> i32 {
    let instructions = format!("r{}", raw_instructions.trim());
    let reference = "roygbv";
    let mut total_distance = 0;

    let chars: Vec<char> = instructions.chars().collect();

    for window in chars.windows(2) {
        let start_char = window[0];
        let finish_char = window[1];

        let start_index = reference.find(start_char);
        let finish_index = reference.find(finish_char);

        if let (Some(s), Some(f)) = (start_index, finish_index) {
            let mut diff = f as i32 - s as i32;
            if diff <= 0 {
                diff += 6;
            }
            total_distance += diff;
        }
    }
    total_distance
}

/**
 * CORE LOGIC: Solves Part 1 and Part 2.
 */
fn analyze_instructions(data: &str) -> DayResults {
    let input = data.trim();

    let part1 = calculate_total_distance(input);

    let optimal_order = "rvbgyo";
    let mut counts = HashMap::new();

    for c in input.chars() {
        *counts.entry(c).or_insert(0) += 1;
    }

    let mut rearranged = String::new();
    for c in optimal_order.chars() {
        if let Some(&count) = counts.get(&c) {
            for _ in 0..count {
                rearranged.push(c);
            }
        }
    }

    let part2 = calculate_total_distance(&rearranged);

    DayResults { part1, part2 }
}

/**
 * UNIT TESTS: Verifies logic using provided test cases.
 */
fn run_tests() {
    println!("--- Running Unit Tests ---");

    let p1_tests = vec![
        ("roygbv", 11),
        ("vbgyor", 30),
        ("vvvvvv", 35),
        ("obbvb", 16),
    ];

    let p2_tests = vec![
        ("rybryb", 32),
        ("vrvbvg", 33),
        ("groovyyoyo", 55),
        ("roygbvroygbvroygbv", 103),
    ];

    let mut p1_passed = 0;
    // Using &p1_tests to borrow and avoid the "move" error
    for (input, expected) in &p1_tests {
        let result = calculate_total_distance(input);
        if result == *expected {
            p1_passed += 1;
        } else {
            eprintln!("❌ Part 1 Test FAILED: Input {}, Expected {}, Actual {}", input, expected, result);
        }
    }

    let mut p2_passed = 0;
    // Using &p2_tests to borrow and avoid the "move" error
    for (input, expected) in &p2_tests {
        let result = analyze_instructions(input).part2;
        if result == *expected {
            p2_passed += 1;
        } else {
            eprintln!("❌ Part 2 Test FAILED: Input {}, Expected {}, Actual {}", input, expected, result);
        }
    }

    println!("Part 1: {}/{} passed", p1_passed, p1_tests.len());
    println!("Part 2: {}/{} passed", p2_passed, p2_tests.len());

    if p1_passed == p1_tests.len() && p2_passed == p2_tests.len() {
        println!("✅ ALL TESTS PASSED!");
    } else {
        println!("❌ SOME TESTS FAILED.");
        process::exit(1);
    }
}

/**
 * FILE READER: Reads a file and uses the core logic.
 */
fn read_file_content(file_path: &str) -> Result<(), Box<dyn Error>> {
    let data = fs::read_to_string(file_path)
        .map_err(|_| format!("Error: File not found at \"{}\"", file_path))?;

    let results = analyze_instructions(&data);

    println!("part 1");
    println!("{}", results.part1);
    println!("part 2");
    println!("{}", results.part2);

    Ok(())
}

// The main function is required for the program to run
fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  cargo run -- <filename>  (Read a file)");
        eprintln!("  cargo run -- --test      (Run unit tests)");
        process::exit(1);
    }

    let arg = &args[1];

    if arg == "--test" {
        run_tests();
    } else {
        if let Err(e) = read_file_content(arg) {
            eprintln!("{}", e);
            process::exit(1);
        }
    }
}
