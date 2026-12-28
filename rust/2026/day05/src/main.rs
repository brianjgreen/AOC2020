use regex::Regex;
use std::env;
use std::error::Error;
use std::fs;
use std::process;

/**
 * CORE LOGIC: Applies a single instruction to the current register value R0.
 */
fn apply_instruction(current_r0: i64, inst: &str) -> i64 {
    // Replacement rule: digit1 -> digit2
    if inst.contains("->") {
        let parts: Vec<&str> = inst.split("->").collect();
        if parts.len() == 2 {
            let from = parts[0].trim();
            let to = parts[1].trim();
            let s_r0 = current_r0.to_string();
            let new_s_r0 = s_r0.replace(from, to);
            return new_s_r0.parse::<i64>().unwrap_or(0);
        }
    }

    // Multiplication rule: * number
    if inst.starts_with('*') {
        if let Ok(num) = inst[1..].parse::<i64>() {
            return current_r0 * num;
        }
    }

    // Division rule: / number
    if inst.starts_with('/') {
        if let Ok(num) = inst[1..].parse::<i64>() {
            return current_r0 / num; // Rust integer division rounds toward zero (equivalent to Math.floor for positive)
        }
    }

    // Octal rule: oct
    if inst == "oct" {
        // Convert number to octal string, then parse that string as a decimal number
        let octal_str = format!("{:o}", current_r0);
        return octal_str.parse::<i64>().unwrap_or(0);
    }

    // Backspace rule: bksp
    if inst == "bksp" {
        return current_r0 / 10;
    }

    // Number rule: multiply R0 by 10 and add the number
    if let Ok(num) = inst.parse::<i64>() {
        return (current_r0 * 10) + num;
    }

    current_r0
}

fn main() -> Result<(), Box<dyn Error>> {
    // 1. Handle Command Line Arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Please provide a filename as a command line argument.");
        process::exit(1);
    }

    // 2. Read File
    let file_content = fs::read_to_string(&args[1])?;

    // 3. Extract instructions inside brackets []
    let re = Regex::new(r"\[(.*?)\]")?;
    let instructions: Vec<&str> = re.captures_iter(&file_content)
        .map(|cap| cap.get(1).unwrap().as_str())
        .collect();

    if instructions.is_empty() {
        eprintln!("No instructions found within brackets [].");
        process::exit(1);
    }

    println!("Instructions found: {:?}", instructions);
    println!("--------------------------------------------------");

    // We use a Vec to keep track of unique numbers in the order they were found, 
    // mirroring the TypeScript logic.
    let mut unique_numbers: Vec<i64> = Vec::new();

    // Helper to run a sequence and store results
    let mut run_sequence = |seq: Vec<&str>| {
        let mut r0 = 0;
        for inst in &seq {
            r0 = apply_instruction(r0, inst);
        }
        
        // Print the combination attempt
        let seq_display: Vec<&str> = seq.iter().cloned().collect();
        println!("Trying: {:?} -> Result: {}", seq_display, r0);

        if !unique_numbers.contains(&r0) {
            unique_numbers.push(r0);
        }
    };

    let instr_count = instructions.len();

    // 1-step combinations
    for i in 0..instr_count {
        run_sequence(vec![instructions[i]]);
    }

    // 2-step combinations
    for i in 0..instr_count {
        for j in 0..instr_count {
            run_sequence(vec![instructions[i], instructions[j]]);
        }
    }

    // 3-step combinations
    for i in 0..instr_count {
        for j in 0..instr_count {
            for k in 0..instr_count {
                run_sequence(vec![instructions[i], instructions[j], instructions[k]]);
            }
        }
    }

    // Final Results
    println!("\n--- Final Results ---");
    println!("Unique Numbers: {:?}", unique_numbers);

    let part1: i64 = unique_numbers.iter().sum();
    println!("Part 1: {}", part1);

    Ok(())
}
