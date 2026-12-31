use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn read_file_lines(filename: &str) -> io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut lines = Vec::new();
    for line in reader.lines() {
        lines.push(line?);
    }
    Ok(lines)
}

fn num_circ_paths(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(_) => return,
    };

    let mut guard_x = -1;
    let mut guard_y = -1;
    let guard_x_dir = 0;
    let guard_y_dir = -1;
    let max_x = lines[0].len() as i32;
    let max_y = lines.len() as i32;
    
    let mut area: Vec<Vec<char>> = Vec::new();

    for (y, line) in lines.iter().enumerate() {
        if let Some(x) = line.find('^') {
            guard_y = y as i32;
            guard_x = x as i32;
            println!("x: {} y: {} xDir: {} yDir: {} GUARD!", guard_x, guard_y, guard_x_dir, guard_y_dir);
        }
        area.push(line.chars().collect());
    }

    let mut total = 0;

    for y in 0..max_y {
        for x in 0..max_x {
            if area[y as usize][x as usize] == '#' {
                continue;
            }
            if x == guard_x && y == guard_y {
                continue;
            }

            // Set temporary wall
            area[y as usize][x as usize] = '#';
            
            let save_guard_x = guard_x;
            let save_guard_y = guard_y;
            let save_guard_x_dir = guard_x_dir;
            let save_guard_y_dir = guard_y_dir;
            
            let mut current_x = save_guard_x;
            let mut current_y = save_guard_y;
            let mut current_x_dir = save_guard_x_dir;
            let mut current_y_dir = save_guard_y_dir;
            
            let mut i = 1000000;
            while current_x >= 0 && current_x < max_x && current_y >= 0 && current_y < max_y && i > 0 {
                if current_y + current_y_dir < 0 
                    || current_x + current_x_dir < 0 
                    || current_y + current_y_dir >= max_y 
                    || current_x + current_x_dir >= max_x 
                {
                    break;
                }

                // Simulation of the "while wall" loop in Go
                while area[(current_y + current_y_dir) as usize][(current_x + current_x_dir) as usize] == '#' {
                    if current_x_dir == 0 && current_y_dir == -1 {
                        current_x_dir = 1;
                        current_y_dir = 0;
                    } else if current_x_dir == 1 && current_y_dir == 0 {
                        current_x_dir = 0;
                        current_y_dir = 1;
                    } else if current_x_dir == 0 && current_y_dir == 1 {
                        current_x_dir = -1;
                        current_y_dir = 0;
                    } else if current_x_dir == -1 && current_y_dir == 0 {
                        current_x_dir = 0;
                        current_y_dir = -1;
                    } else {
                        println!("CONFUSED GUARD!!!");
                        break;
                    }
                }

                current_x += current_x_dir;
                current_y += current_y_dir;
                i -= 1;
            }

            if i <= 0 {
                total += 1;
            }

            // Reset area and guard
            area[y as usize][x as usize] = '.';
        }
    }

    println!("{} P2 total: {}", filename, total);
}

fn guard_path(filename: &str) {
    let lines_raw = match read_file_lines(filename) {
        Ok(l) => l,
        Err(_) => return,
    };

    let mut guard_x = -1;
    let mut guard_y = -1;
    let mut guard_x_dir = 0;
    let mut guard_y_dir = -1;
    let max_x = lines_raw[0].len() as i32;
    let max_y = lines_raw.len() as i32;

    let mut area: Vec<Vec<char>> = Vec::new();
    for (y, line) in lines_raw.iter().enumerate() {
        if let Some(x) = line.find('^') {
            guard_y = y as i32;
            guard_x = x as i32;
            println!("x: {} y: {} xDir: {} yDir: {} GUARD!", guard_x, guard_y, guard_x_dir, guard_y_dir);
        }
        // The Go code appends a space to every line
        let mut chars: Vec<char> = line.chars().collect();
        chars.push(' ');
        area.push(chars);
    }

    // The Go code appends an extra line of spaces
    let extra_line = vec![' '; (max_x + 1) as usize];
    area.push(extra_line);

    // Set starting position to 'X'
    area[guard_y as usize][guard_x as usize] = 'X';

    while guard_x >= 0 && guard_x < max_x && guard_y >= 0 && guard_y < max_y {
        area[guard_y as usize][guard_x as usize] = 'X';

        if guard_y + guard_y_dir < 0 || guard_x + guard_x_dir < 0 {
            break;
        }

        if area[(guard_y + guard_y_dir) as usize][(guard_x + guard_x_dir) as usize] == '#' {
            if guard_x_dir == 0 && guard_y_dir == -1 {
                guard_x_dir = 1;
                guard_y_dir = 0;
            } else if guard_x_dir == 1 && guard_y_dir == 0 {
                guard_x_dir = 0;
                guard_y_dir = 1;
            } else if guard_x_dir == 0 && guard_y_dir == 1 {
                guard_x_dir = -1;
                guard_y_dir = 0;
            } else if guard_x_dir == -1 && guard_y_dir == 0 {
                guard_x_dir = 0;
                guard_y_dir = -1;
            } else {
                println!("CONFUSED GUARD!!!");
                break;
            }
        }

        guard_x += guard_x_dir;
        guard_y += guard_y_dir;
    }

    let mut total = 0;
    for line in area {
        for c in line {
            if c == 'X' {
                total += 1;
            }
        }
    }
    println!("{} total {}", filename, total);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }

    let filename = &args[1];
    guard_path(filename);
    num_circ_paths(filename);
}
