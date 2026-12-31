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

#[derive(Debug, Clone)]
struct Robot {
    pos_x: i32,
    pos_y: i32,
    velo_x: i32,
    velo_y: i32,
}

fn print_robots(robots: &[Robot]) {
    // Fixed size based on the Go code [103][101]
    let mut field = vec![vec!["."; 101]; 103];

    for r in robots {
        // Ensure we don't index out of bounds if robots move outside 103x101
        if r.pos_y >= 0 && r.pos_y < 103 && r.pos_x >= 0 && r.pos_x < 101 {
            field[r.pos_y as usize][r.pos_x as usize] = "#";
        }
    }

    for row in field {
        let row_str: String = row.join("");
        println!("{}", row_str);
    }
}

fn calc_quad(robots: &[Robot], max_x: i32, max_y: i32) -> i32 {
    let mut quad = [0, 0, 0, 0];
    for r in robots {
        let x = r.pos_x;
        let y = r.pos_y;
        let mid_x = max_x / 2;
        let mid_y = max_y / 2;
        if x < mid_x && y < mid_y {
            quad[0] += 1;
        } else if x > mid_x && y < mid_y {
            quad[1] += 1;
        } else if x < mid_x && y > mid_y {
            quad[2] += 1;
        } else if x > mid_x && y > mid_y {
            quad[3] += 1;
        }
    }
    quad[0] * quad[1] * quad[2] * quad[3]
}

fn calc_robots(filename: &str, max_x: i32, max_y: i32, max_iter: i32) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let mut robots: Vec<Robot> = Vec::new();

    for line in lines {
        // Parsing logic matching the Go split chain
        let p: Vec<&str> = line.split(' ').collect();
        let po: Vec<&str> = p[0].split('=').collect();
        let pos: Vec<&str> = po[1].split(',').collect();
        let v: Vec<&str> = p[1].split('=').collect();
        let ve: Vec<&str> = v[1].split(',').collect();

        let px = pos[0].parse::<i32>().unwrap_or(0);
        let py = pos[1].parse::<i32>().unwrap_or(0);
        let vx = ve[0].parse::<i32>().unwrap_or(0);
        let vy = ve[1].parse::<i32>().unwrap_or(0);
        
        robots.push(Robot { pos_x: px, pos_y: py, velo_x: vx, velo_y: vy });
    }

    let mut i = 0;
    let mut danger = 0;
    while i < max_iter {
        for r in &mut robots {
            r.pos_x += r.velo_x;
            r.pos_y += r.velo_y;

            // Using while loops to mirror Go's "for" wrapping logic
            while r.pos_x < 0 {
                r.pos_x += max_x;
            }
            while r.pos_x >= max_x {
                r.pos_x -= max_x;
            }
            while r.pos_y < 0 {
                r.pos_y += max_y;
            }
            while r.pos_y >= max_y {
                r.pos_y -= max_y;
            }
        }

        if max_iter > 100 {
            // Note: Replicating the Go call calcQuad(robots, max_y, max_y) exactly
            let calc_danger = calc_quad(&robots, max_y, max_y);
            if danger == 0 {
                danger = calc_danger;
            }
            if calc_danger < danger {
                danger = calc_danger;
                println!("danger {}", danger);
                print_robots(&robots);
                println!("Part 2: {}", i + 1);
            }
        }
        i += 1;
    }

    println!("{} Part 1: {}", filename, calc_quad(&robots, max_x, max_y));
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    // Replicating the main calls from Go
    calc_robots(filename, 101, 103, 101 * 103);
    calc_robots(filename, 101, 103, 100);
    println!("Use the last printouts for parts 1 and 2 for the final answers.")
    // If you want to test with example.dat, you'd run the binary with that file
}
