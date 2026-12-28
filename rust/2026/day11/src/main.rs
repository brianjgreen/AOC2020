use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process;

fn main() -> Result<(), Box<dyn Error>> {
    // 1. Handle command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <filename>", args[0]);
        process::exit(1);
    }

    // 2. Open file with a BufReader for efficiency
    let file = File::open(&args[1])?;
    let reader = BufReader::new(file);

    // Initial value as 64-bit signed integer
    let mut acc: i64 = 2026;

    for line_result in reader.lines() {
        let line = line_result?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        // 1. Split the line into the instruction and the optional condition
        // Mirroring the C++ logic: look for " if "
        let (instruction, condition) = if let Some(if_pos) = trimmed.find(" if ") {
            (&trimmed[..if_pos], Some(&trimmed[if_pos + 4..]))
        } else {
            (trimmed, None)
        };

        // 2. Evaluate condition if it exists
        if let Some(cond) = condition {
            let mut condition_met = false;
            
            if let Some(lt_pos) = cond.find('<') {
                // Parse Y from the part after '<'
                if let Ok(y) = cond[lt_pos + 1..].trim().parse::<i64>() {
                    if acc < y {
                        condition_met = true;
                    }
                }
            } else if let Some(gt_pos) = cond.find('>') {
                // Parse Y from the part after '>'
                if let Ok(y) = cond[gt_pos + 1..].trim().parse::<i64>() {
                    if acc > y {
                        condition_met = true;
                    }
                }
            }

            if !condition_met {
                continue; // Skip instruction if condition is false
            }
        }

        // 3. Process instruction
        // We check for '+' first to identify "acc = acc + X"
        if let Some(plus_pos) = instruction.find('+') {
            if let Ok(x) = instruction[plus_pos + 1..].trim().parse::<i64>() {
                acc += x;
            }
        } 
        // Otherwise, identify "acc = X - acc"
        else if let Some(eq_pos) = instruction.find('=') {
            // Search for the LAST minus sign (mimicking rfind)
            if let Some(minus_pos) = instruction.rfind('-') {
                // X is the part between '=' and the operator '-'
                let x_part = &instruction[eq_pos + 1..minus_pos];
                if let Ok(x) = x_part.trim().parse::<i64>() {
                    acc = x - acc;
                }
            }
        }
    }

    println!("Part 1: {}", acc);

    Ok(())
}
