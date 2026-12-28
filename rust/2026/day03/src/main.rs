use std::collections::HashSet;
use std::env;
use std::error::Error;
use std::fs;
use std::process;

/**
 * CORE LOGIC: Finds the number of squares formed by '#' characters.
 */
fn solve(file_path: &str) -> Result<i32, Box<dyn Error>> {
    // Read file content
    let content = fs::read_to_string(file_path)?;
    let lines: Vec<&str> = content.lines().collect();
    
    // Set to store # positions as (x, y) tuples
    // Equivalent to the TypeScript Record<string, number>
    let mut points = HashSet::new();
    let mut max_chars = 0;
    let max_lines = lines.len();

    // Process the file
    for (y, line) in lines.iter().enumerate() {
        if line.len() > max_chars {
            max_chars = line.len();
        }

        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                points.insert((x, y));
            }
        }
    }

    let mut counter = 0;
    // The limit is the greater of max width or max height
    let limit = max_chars.max(max_lines);
    
    // We collect points into a Vec to avoid borrowing issues while iterating
    let points_vec: Vec<(usize, usize)> = points.iter().cloned().collect();

    // Loop from i = 1 up to the limit
    for i in 1..=limit {
        for &(x, y) in &points_vec {
            // Check if the other three corners of the square exist
            // We check for overflow/bounds implicitly via HashSet::contains
            let right = (x + i, y);
            let bottom = (x, y + i);
            let bottom_right = (x + i, y + i);

            if points.contains(&right) && 
               points.contains(&bottom) && 
               points.contains(&bottom_right) 
            {
                counter += 1;
            }
        }
    }

    Ok(counter)
}

fn main() {
    // Get the filename from command line arguments
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        eprintln!("Error: Please provide a filename as a parameter.");
        eprintln!("Example: cargo run -- input.txt");
        process::exit(1);
    }

    let file_name = &args[1];

    match solve(file_name) {
        Ok(result) => println!("part 1: {}", result),
        Err(e) => {
            eprintln!("An error occurred: {}", e);
            process::exit(1);
        }
    }
}
