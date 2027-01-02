use std::collections::HashSet;
use std::env;
use std::fs::read_to_string;

fn main() {
    // Get filename from command line
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: cargo run <filename>");
        return;
    }
    let filename = &args[1];

    // Read file and strip whitespace from each line
    let content = read_to_string(filename).expect("Could not read file");
    let data_set: Vec<String> = content
        .lines()
        .map(|line| line.trim().to_string())
        .collect();

    // --- Part 1 ---
    let mut total_p1 = 0;

    for sack in &data_set {
        let mid = sack.len() / 2;
        let first_comp = &sack[0..mid];
        let second_comp = &sack[mid..];

        // Find intersection: set(first_comp).intersection(second_comp)
        let set1: HashSet<char> = first_comp.chars().collect();
        let set2: HashSet<char> = second_comp.chars().collect();
        
        // Python's "".join(set.intersection(...))
        let intersection: Vec<char> = set1.intersection(&set2).cloned().collect();
        let item = intersection[0];
        // println!("{}", item);

        // Priority logic matching Python's ord() calculations
        if (item as u32) >= ('a' as u32) {
            let priority = (item as u32) - 96;
            total_p1 += priority;
            // println!("lower {} {} {}", item, item as u32, priority);
        } else {
            let priority = (item as u32) - 38;
            total_p1 += priority;
            // println!("upper {} {} {}", item, item as u32, priority);
        }
    }
    println!("Part 1 Total: {}", total_p1);

    // --- Part 2 ---
    let mut total_p2 = 0;
    // Clone data_set because Part 2 uses .pop() which mutates the vector
    let mut data_set_p2 = data_set.clone();

    while !data_set_p2.is_empty() {
        let first = data_set_p2.pop().unwrap();
        let second = data_set_p2.pop().unwrap();
        let third = data_set_p2.pop().unwrap();
        // println!("{} {} {}", first, second, third);

        // Find intersection of three sets: set.intersection(*map(set, [first, second, third]))
        let s1: HashSet<char> = first.chars().collect();
        let s2: HashSet<char> = second.chars().collect();
        let s3: HashSet<char> = third.chars().collect();

        // Find character common to all three
        let mut common_char = ' ';
        for c in s1 {
            if s2.contains(&c) && s3.contains(&c) {
                common_char = c;
                break;
            }
        }
        // println!("{}", common_char);

        if (common_char as u32) >= ('a' as u32) {
            total_p2 += (common_char as u32) - 96;
        } else {
            total_p2 += (common_char as u32) - 38;
        }
    }
    println!("Part 2 Total: {}", total_p2);
}
