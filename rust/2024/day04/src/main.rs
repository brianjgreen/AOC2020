use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

/// Reads file lines into a Vec of Strings
fn read_file_lines(filename: &str) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();

    for line in reader.lines() {
        lines.push(line?);
    }

    Ok(lines)
}

/// Part 1: Finds the number of "XMAS" sequences (Corrected to 8 directions)
fn num_xmas(grid: &[Vec<u8>]) -> usize {
    let height = grid.len();
    if height == 0 { return 0; }
    let width = grid[0].len();
    let mut count = 0;

    // All 8 directions: 
    // Horizontal, Vertical, and all 4 Diagonals
    let directions: [(isize, isize); 8] = [
        (0, 1),   // Right
        (0, -1),  // Left
        (1, 0),   // Down
        (-1, 0),  // Up
        (1, 1),   // Down-Right
        (-1, -1), // Up-Left
        (1, -1),  // Down-Left
        (-1, 1),  // Up-Right
    ];

    for y in 0..height {
        for x in 0..width {
            // Every XMAS starts with 'X'
            if grid[y][x] == b'X' {
                for &(dy, dx) in &directions {
                    let mut found = true;
                    
                    // Check if M, A, and S follow in this direction
                    for i in 1..4 {
                        let ny = y as isize + (dy * i as isize);
                        let nx = x as isize + (dx * i as isize);

                        if ny >= 0 && ny < height as isize && nx >= 0 && nx < width as isize {
                            let target = match i {
                                1 => b'M',
                                2 => b'A',
                                3 => b'S',
                                _ => b' ',
                            };
                            if grid[ny as usize][nx as usize] != target {
                                found = false;
                                break;
                            }
                        } else {
                            found = false;
                            break;
                        }
                    }
                    if found {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

/// Part 2: Finds the number of "XMAS" patterns centered on 'A'
fn num_mas_in_x(grid: &[Vec<u8>]) -> usize {
    let height = grid.len();
    if height < 3 { return 0; }
    let width = grid[0].len();
    if width < 3 { return 0; }
    let mut count = 0;

    // We skip the edges because an 'A' needs neighbors on all sides
    for y in 1..height - 1 {
        for x in 1..width - 1 {
            // Look for 'A'
            if grid[y][x] == b'A' {
                // Check the four diagonal neighbors
                let tl = grid[y - 1][x - 1]; // Top-Left
                let br = grid[y + 1][x + 1]; // Bottom-Right
                let tr = grid[y - 1][x + 1]; // Top-Right
                let bl = grid[y + 1][x - 1]; // Bottom-Left

                // One diagonal (TL-BR) must be M-S or S-M
                let diag1 = (tl == b'M' && br == b'S') || (tl == b'S' && br == b'M');
                // The other diagonal (TR-BL) must be M-S or S-M
                let diag2 = (tr == b'M' && bl == b'S') || (tr == b'S' && bl == b'M');

                if diag1 && diag2 {
                    count += 1;
                }
            }
        }
    }

    count
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Error: No file path provided.");
        eprintln!("Usage: cargo run -- <file_path>");
        std::process::exit(1);
    }

    let file_path = &args[1];

    let lines = match read_file_lines(file_path) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            std::process::exit(1);
        }
    };

    // Convert to a 2D grid of bytes for performance
    let grid: Vec<Vec<u8>> = lines.iter().map(|s| s.as_bytes().to_vec()).collect();

    let part1 = num_xmas(&grid);
    let part2 = num_mas_in_x(&grid);

    println!("{} total: {}", file_path, part1);
    println!("{} P2 total: {}", file_path, part2);
}
