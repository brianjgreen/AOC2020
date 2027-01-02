use std::env;
use std::fs;

fn main() {
    // Get filename from command line
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    // Read file and convert characters to integers
    // Python: [list(map(int, row)) for row in data_set]
    let content = fs::read_to_string(filename).expect("Could not read file");
    let east_west: Vec<Vec<i32>> = content
        .lines()
        .map(|line| {
            line.chars()
                .filter_map(|c| c.to_digit(10).map(|d| d as i32))
                .collect()
        })
        .collect();

    // Create the transposed grid
    // Python: [[east_west[j][i] for j in range(len(east_west))] for i in range(len(east_west[0]))]
    let north_south: Vec<Vec<i32>> = (0..east_west[0].len())
        .map(|i| (0..east_west.len()).map(|j| east_west[j][i]).collect())
        .collect();

    let max_east = north_south.len(); // Number of columns
    let max_south = east_west.len();   // Number of rows

    // --- Part 1 ---
    // Python: visible = len(east_west) * 2 + (len(north_south) - 2) * 2
    let mut visible = (max_south * 2) + ((max_east - 2) * 2);

    for x in 1..max_east - 1 {
        for y in 1..max_south - 1 {
            let tree = east_west[y][x];
            
            // Python: max(east_west[y][:x]) < tree ... etc
            let west_max = east_west[y][..x].iter().max().unwrap();
            let east_max = east_west[y][x + 1..].iter().max().unwrap();
            let north_max = north_south[x][..y].iter().max().unwrap();
            let south_max = north_south[x][y + 1..].iter().max().unwrap();

            if *west_max < tree || *east_max < tree || *north_max < tree || *south_max < tree {
                visible += 1;
            }
        }
    }
    println!("Part 1: {}", visible);

    // --- Part 2 ---
    let mut scenic_score = 0;

    for x in 1..max_east - 1 {
        for y in 1..max_south - 1 {
            let tree = east_west[y][x];
            let mut score = 1;

            // Define the 4 directions
            // West and North are reversed to look "outwards" from the tree
            let west: Vec<i32> = east_west[y][..x].iter().rev().cloned().collect();
            let east: Vec<i32> = east_west[y][x + 1..].iter().cloned().collect();
            let north: Vec<i32> = north_south[x][..y].iter().rev().cloned().collect();
            let south: Vec<i32> = north_south[x][y + 1..].iter().cloned().collect();

            let directions = [west, east, north, south];

            for dir in directions.iter() {
                let mut num_of_trees = 0;
                let mut found_limit = false;
                
                for &t in dir {
                    if !found_limit {
                        num_of_trees += 1;
                    }
                    if t >= tree {
                        found_limit = true;
                    }
                }
                score *= num_of_trees;
            }

            if score > scenic_score {
                scenic_score = score;
            }
        }
    }
    println!("Part 2: {}", scenic_score);
}
