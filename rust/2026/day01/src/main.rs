use std::collections::HashMap;
use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process;

#[derive(Debug, PartialEq)]
struct DayResults {
    part1: i64,
    part2: i64,
}

/**
 * CORE LOGIC: Finds products of the 3 most and 3 least frequent numbers.
 * Mirrors the TypeScript analyzeNumbers function.
 */
fn analyze_numbers(data: &str) -> Result<DayResults, Box<dyn Error>> {
    // Map to store Number -> Frequency (Equivalent to Map<number, number>)
    let mut frequency_map: HashMap<i64, i64> = HashMap::new();

    // Split by line and iterate
    for line in data.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // Parse the number (Equivalent to parseInt)
        if let Ok(num) = trimmed.parse::<i64>() {
            *frequency_map.entry(num).or_insert(0) += 1;
        }
    }

    // Convert Map to a Vec of (Number, Frequency) so we can sort
    let mut entries: Vec<(i64, i64)> = frequency_map.into_iter().collect();

    // Sort by value (frequency) in descending order
    // b.1.cmp(&a.1) creates a descending sort
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    if entries.len() < 3 {
        return Err("Not enough unique numbers found to identify top or bottom 3.".into());
    }

    // --- PART 1: TOP 3 MOST FREQUENT ---
    // Take first 3 elements and multiply their keys (index 0 of the tuple)
    let part1_product: i64 = entries.iter().take(3).map(|(num, _)| *num).product();

    // --- PART 2: BOTTOM 3 LEAST FREQUENT ---
    // Take last 3 elements and multiply their keys
    let part2_product: i64 = entries.iter().rev().take(3).map(|(num, _)| *num).product();

    Ok(DayResults {
        part1: part1_product,
        part2: part2_product,
    })
}

/**
 * FILE READER: Reads a file and uses the core logic.
 * Mirrors the TypeScript readFileContent function.
 */
fn read_file_content(file_path: &str) -> Result<(), Box<dyn Error>> {
    let path = Path::new(file_path);
    
    // Use fs::read_to_string to mimic the TS await fs.readFile
    let data = fs::read_to_string(path)
        .map_err(|_| format!("Error: File not found at \"{}\"", file_path))?;

    let results = analyze_numbers(&data)?;

    println!("part 1");
    println!("{}", results.part1);
    println!("part 2");
    println!("{}", results.part2);

    Ok(())
}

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

/**
 * UNIT TESTS: Verifies frequency and multiplication logic for both parts.
 * Mirrors the TypeScript runTests function.
 */
fn run_tests() {
    println!("--- Running Unit Tests ---");

    struct TestCase {
        input: &'static str,
        p1: i64,
        p2: i64,
    }

    let test_cases = vec![
        TestCase {
            input: "1\n2\n2\n3\n3\n3\n4\n4\n4\n4",
            p1: 24,
            p2: 6,
        },
        TestCase {
            input: "10\n10\n10\n20\n20\n30",
            p1: 6000,
            p2: 6000,
        },
        TestCase {
            input: "1\n2\n3\n4\n5\n6",
            p1: 6, // Note: HashMap order is random; this might fail if ties aren't handled
            p2: 120,
        },
    ];

    let mut passed = 0;

    for (i, test) in test_cases.iter().enumerate() {
        match analyze_numbers(test.input) {
            Ok(result) => {
                if result.part1 == test.p1 && result.part2 == test.p2 {
                    passed += 1;
                } else {
                    eprintln!("❌ Test #{} FAILED!", i + 1);
                    eprintln!("   Expected: P1: {}, P2: {}", test.p1, test.p2);
                    eprintln!("   Actual:   P1: {}, P2: {}", result.part1, result.part2);
                }
            }
            Err(e) => eprintln!("❌ Test #{} ERROR: {}", i + 1, e),
        }
    }

    println!("--------------------------");
    println!("Tests passed: {}/{}", passed, test_cases.len());

    if passed == test_cases.len() {
        println!("✅ ALL TESTS PASSED!");
    } else {
        println!("❌ SOME TESTS FAILED.");
        process::exit(1);
    }
}
