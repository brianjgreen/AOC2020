use std::collections::HashSet;
use std::env;
use std::fs;

fn move_it(direction: &str) -> (i32, i32) {
    match direction {
        "U" => (0, 1),
        "D" => (0, -1),
        "R" => (1, 0),
        "L" => (-1, 0),
        _ => {
            println!("UNKNOWN DIRECTION!");
            (0, 0)
        }
    }
}

fn calculate_dist(p1: [i32; 2], p2: [i32; 2]) -> i32 {
    // Mirroring Python's int(math.dist([x1, y1], [x2, y2]))
    let dx = p1[0] - p2[0];
    let dy = p1[1] - p2[1];
    (((dx * dx + dy * dy) as f64).sqrt()) as i32
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    let content = fs::read_to_string(filename).expect("Could not read file");
    let data_set: Vec<Vec<String>> = content
        .lines()
        .map(|line| line.split_whitespace().map(|s| s.to_string()).collect())
        .collect();

    // --- Part 1 ---
    let mut head_x = 0;
    let mut head_y = 0;
    let mut tail_x = 0;
    let mut tail_y = 0;
    let mut tracker_p1 = HashSet::new();
    tracker_p1.insert((tail_x, tail_y));

    for cmd in &data_set {
        let direction = &cmd[0];
        let steps: usize = cmd[1].parse().unwrap();

        for _ in 0..steps {
            let (dx, dy) = move_it(direction);
            head_x += dx;
            head_y += dy;

            let distance = calculate_dist([tail_x, tail_y], [head_x, head_y]);
            if distance >= 2 {
                if tail_y != head_y {
                    if head_y > tail_y { tail_y += 1; } else { tail_y -= 1; }
                }
                if tail_x != head_x {
                    if head_x > tail_x { tail_x += 1; } else { tail_x -= 1; }
                }
            }
            tracker_p1.insert((tail_x, tail_y));
        }
    }
    println!("Part 1: {}", tracker_p1.len());

    // --- Part 2 ---
    let mut knots = vec![[0, 0]; 10];
    let mut tracker_p2 = HashSet::new();
    tracker_p2.insert((0, 0));

    for cmd in &data_set {
        let direction = &cmd[0];
        let steps: usize = cmd[1].parse().unwrap();

        for _ in 0..steps {
            let (dx, dy) = move_it(direction);
            knots[0][0] += dx;
            knots[0][1] += dy;

            for k in 0..9 {
                let distance = calculate_dist(knots[k+1], knots[k]);
                if distance >= 2 {
                    if knots[k+1][1] != knots[k][1] {
                        if knots[k][1] > knots[k+1][1] { knots[k+1][1] += 1; } 
                        else { knots[k+1][1] -= 1; }
                    }
                    if knots[k+1][0] != knots[k][0] {
                        if knots[k][0] > knots[k+1][0] { knots[k+1][0] += 1; } 
                        else { knots[k+1][0] -= 1; }
                    }
                }
            }
            tracker_p2.insert((knots[9][0], knots[9][1]));
        }
    }
    println!("Part 2: {}", tracker_p2.len());
}
