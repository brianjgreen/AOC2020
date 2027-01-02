use std::collections::HashMap;
use std::env;
use std::fs;

fn main() {
    // Get filename from command line
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    // Read file and split into words
    let content = fs::read_to_string(filename).expect("Could not read file");
    let data_set: Vec<Vec<String>> = content
        .lines()
        .map(|line| line.split_whitespace().map(|s| s.to_string()).collect())
        .collect();

    let mut register_v = 1;
    let mut execute: HashMap<i32, i32> = HashMap::new();
    let mut program_counter = 1;

    // Simulation loop
    for instruction in &data_set {
        execute.insert(program_counter, register_v);
        program_counter += 1;

        if instruction[0] == "addx" {
            let val: i32 = instruction[1].parse().unwrap();
            register_v += val;
            execute.insert(program_counter, register_v);
            program_counter += 1;
        }
    }

    // --- Part 1 ---
    let mut signal = 0;
    let cycles = [19, 59, 99, 139, 179, 219];
    for &state in &cycles {
        if let Some(&reg) = execute.get(&state) {
            signal += reg * (state + 1);
        }
    }
    println!("Part 1: {}", signal);

    // --- Part 2 ---
    println!("Part 2:");
    print!(" "); // This is a workaround for the fact that the first cycle is 1, not 0. The CRT starts drawing at cycle 0, so we need to offset by 1.
    // We use a range instead of execute.items() because Rust HashMaps are not ordered
    for cycle in 1..program_counter {
        let val = *execute.get(&cycle).unwrap();
        let h_sync = cycle % 40;

        if h_sync >= val - 1 && h_sync <= val + 1 {
            print!("#");
        } else {
            print!(".");
        }

        if h_sync == 39 {
            println!();
        }
    }
}
