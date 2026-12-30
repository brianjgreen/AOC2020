use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::process;

fn main() -> io::Result<()> {
    // 1. Handle Command Line Arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: No file path provided.");
        eprintln!("Usage: cargo run -- <file_path>");
        process::exit(1);
    }
    let file_path = &args[1];

    // 2. Read the file into a grid (Vec of Vec of bytes)
    // We use bytes (u8) because it's much faster for character comparison
    let file = File::open(file_path).map_err(|e| {
        eprintln!("Error: Could not open file '{}': {}", file_path, e);
        e
    })?;
    let reader = io::BufReader::new(file);

    let mut grid: Vec<Vec<u8>> = Vec::new();
    for line in reader.lines() {
        grid.push(line?.into_bytes());
    }

    if grid.is_empty() {
        println!("2025 Day 04 Part 1: 0");
        return Ok(());
    }

    let max_y = grid.len();
    let max_x = grid[0].len();

    let mut num_of_rolls = 0;

    // 3. Iterate through the grid
    // Note: We use y as the outer loop for better cache performance (row-major)
    for y in 0..max_y {
        for x in 0..max_x {
            // Only check cells that contain '@'
            if grid[y][x] != b'@' {
                continue;
            }

            let mut num_of_found_rolls = 0;

            // 4. Check 3x3 neighborhood
            // We use isize to allow negative offsets (-1)
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let check_y = (y as isize) + dy;
                    let check_x = (x as isize) + dx;

                    // Bounds check
                    if check_y >= 0 
                        && check_y < max_y as isize 
                        && check_x >= 0 
                        && check_x < max_x as isize 
                    {
                        // Convert back to usize for indexing
                        if grid[check_y as usize][check_x as usize] == b'@' {
                            num_of_found_rolls += 1;
                        }
                    }
                }
            }

            // If the '@' has fewer than 5 '@' neighbors (including itself), it rolls
            if num_of_found_rolls < 5 {
                num_of_rolls += 1;
            }
        }
    }

    println!("2025 Day 04 Part 1: {}", num_of_rolls);

    Ok(())
}
