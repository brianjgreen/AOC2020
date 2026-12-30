use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;

fn main() -> Result<(), Box<dyn Error>> {
    // 1. Handle file path
    // To use a hardcoded path like the C# code: let file_path = "../../data/2025/day01.dat";
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <filename>");
        process::exit(1);
    }
    let file_path = &args[1];

    // 2. Initialize variables
    let mut times_at_0 = 0;
    let mut ticks_when_0 = 0;
    let mut dial_num = 50;

    // 3. Open and read file
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    for line_result in reader.lines() {
        let line = line_result?;
        if line.is_empty() {
            continue;
        }

        // Parse direction and rotation amount
        // line[0] is the direction, line[1..] is the number
        let direction = if line.starts_with('L') { -1 } else { 1 };
        
        // Parse the number part (equivalent to line.Substring(1))
        let rotations: i32 = line[1..].trim().parse()?;

        // Calculate the final position for this line
        // Rust's % is a remainder operator. We handle negatives manually to match C#
        let mut new_dial = (dial_num + (direction * rotations)) % 100;

        // Process every single "tick" of the dial to count how many times we hit 0
        let mut tick_of_dial = dial_num;
        for _ in 0..rotations {
            tick_of_dial += direction;
            
            // Manual wrap-around for the tick counter
            if tick_of_dial < 0 {
                tick_of_dial += 100;
            } else if tick_of_dial > 99 {
                tick_of_dial -= 100;
            }

            if tick_of_dial == 0 {
                ticks_when_0 += 1;
            }
        }

        // Ensure new_dial is positive (handling the remainder of negative numbers)
        if new_dial < 0 {
            new_dial += 100;
        }

        dial_num = new_dial;

        // Check if the dial ended on 0 after the full rotation
        if dial_num == 0 {
            times_at_0 += 1;
        }
    }

    println!("2025 Day 01 Part 1: {}", times_at_0);
    println!("2025 Day 01 Part 2: {}", ticks_when_0);

    Ok(())
}
