use std::env;
use std::fs;

fn main() {
    // Get the filename from the command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    // Read file and split into lines (equivalent to readlines and strip)
    let content = fs::read_to_string(filename).expect("Could not read file");
    let data_set: Vec<&str> = content.lines().collect();

    let mut total_part1 = 0;
    let mut total_part2 = 0;

    for elf in data_set {
        // Split by comma
        let pair: Vec<&str> = elf.split(',').collect();
        
        // Split by hyphen
        let elf_one_bounds: Vec<&str> = pair[0].split('-').collect();
        let elf_two_bounds: Vec<&str> = pair[1].split('-').collect();

        // Parse strings to integers
        let start1: i32 = elf_one_bounds[0].parse().unwrap();
        let end1: i32 = elf_one_bounds[1].parse().unwrap();
        let start2: i32 = elf_two_bounds[0].parse().unwrap();
        let end2: i32 = elf_two_bounds[1].parse().unwrap();

        // Mirror Python's: list(range(int(elf_one[0]), int(elf_one[1]) + 1))
        let elf_one: Vec<i32> = (start1..=end1).collect();
        let elf_two: Vec<i32> = (start2..=end2).collect();

        // Part 1: all(x in elf_one for x in elf_two) or all(x in elf_two for x in elf_one)
        if elf_two.iter().all(|x| elf_one.contains(x)) 
           || elf_one.iter().all(|x| elf_two.contains(x)) {
            total_part1 += 1;
        }

        // Part 2: any(x in elf_one for x in elf_two)
        if elf_two.iter().any(|x| elf_one.contains(x)) {
            total_part2 += 1;
        }
    }

    println!("Part 1: {}", total_part1);
    println!("Part 2: {}", total_part2);
}
