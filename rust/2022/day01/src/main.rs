use std::env;
use std::fs::read_to_string;

fn main() {
    // Get the filename from command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: cargo run <filename>");
        return;
    }
    let filename = &args[1];

    // Read file and strip whitespace from each line to match Python's .strip()
    let content = read_to_string(filename).expect("Could not read file");
    let data_set: Vec<String> = content
        .lines()
        .map(|line| line.trim().to_string())
        .collect();

    println!("{:?}", data_set);

    // --- Part 1 ---
    let mut elf = 1;
    let mut top_elf = 1;
    let mut most_calories = 0;
    let mut calories = 0;

    for food in &data_set {
        if food == "" {
            if calories > most_calories {
                most_calories = calories;
                top_elf = elf;
            }
            calories = 0;
            elf += 1;
        } else {
            // Parse string to integer
            calories += food.parse::<i32>().expect("Please ensure data contains only numbers");
        }
    }
    println!("elf={} cal={}", top_elf, most_calories);

    // --- Part 2 ---
    let mut elf_count = 1; // renamed to avoid conflict with part 1
    let mut calories_list = Vec::new();
    let mut acc_cal = 0;

    for food in &data_set {
        if food == "" {
            calories_list.push(acc_cal);
            elf_count += 1;
            acc_cal = 0;
        } else {
            acc_cal += food.parse::<i32>().expect("Please ensure data contains only numbers");
        }
    }
    // Add the final accumulated calories (matching the Python script logic)
    calories_list.push(acc_cal);

    // Sort descending
    calories_list.sort_by(|a, b| b.cmp(a));
    
    println!("{:?}", calories_list);
    println!("{}", calories_list[0] + calories_list[1] + calories_list[2]);
}
