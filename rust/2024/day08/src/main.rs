use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

// Struct to match the Go Ant type
// We derive PartialEq and Eq so we can use != and .contains()
#[derive(Debug, PartialEq, Eq, Clone)]
struct Ant {
    name: char,
    pos_x: i32,
    pos_y: i32,
}

fn read_file_lines(filename: &str) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();
    for line in reader.lines() {
        lines.push(line?);
    }
    Ok(lines)
}

fn find_ants(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(_) => return,
    };

    let mut ants: Vec<Ant> = Vec::new();
    let max_y = lines.len() as i32;
    let max_x = if lines.is_empty() { 0 } else { lines[0].len() as i32 };
    let mut antinodes: Vec<Ant> = Vec::new();

    // First pass: find all ants
    for (y, line) in lines.iter().enumerate() {
        for (x, spot) in line.chars().enumerate() {
            if spot != '.' {
                ants.push(Ant {
                    name: spot,
                    pos_x: x as i32,
                    pos_y: y as i32,
                });
            }
        }
    }

    // Nested loop to find reflections (matching the Go algo)
    for a in &ants {
        for b in &ants {
            // a.name == b.name && a != b
            if a.name == b.name && a != b {
                let anti = Ant {
                    name: ' ',
                    pos_x: a.pos_x + (a.pos_x - b.pos_x),
                    pos_y: a.pos_y + (a.pos_y - b.pos_y),
                };

                // Boundary checks and contains check
                if anti.pos_x >= 0 
                    && anti.pos_x < max_x 
                    && anti.pos_y >= 0 
                    && anti.pos_y < max_y 
                    && !antinodes.contains(&anti) 
                {
                    antinodes.push(anti);
                }
            }
        }
    }

    println!("{:?}", antinodes);
    println!("{} {}", filename, antinodes.len());
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }

    let filename = &args[1];
    find_ants(filename);
}
