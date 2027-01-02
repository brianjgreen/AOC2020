use std::collections::HashMap;
use std::env;
use std::fs;

fn get_initial_data() -> (HashMap<i32, Vec<char>>, usize, usize) {
    let mut data = HashMap::new();
    data.insert(1, vec!['B', 'W', 'N']);
    data.insert(2, vec!['L', 'Z', 'S', 'P', 'T', 'D', 'M', 'B']);
    data.insert(3, vec!['Q', 'H', 'Z', 'W', 'R']);
    data.insert(4, vec!['W', 'D', 'V', 'J', 'Z', 'R']);
    data.insert(5, vec!['S', 'H', 'M', 'B']);
    data.insert(6, vec!['L', 'G', 'N', 'J', 'H', 'V', 'P', 'B']);
    data.insert(7, vec!['J', 'Q', 'Z', 'F', 'H', 'D', 'L', 'S']);
    data.insert(8, vec!['W', 'S', 'F', 'J', 'G', 'Q', 'B']);
    data.insert(9, vec!['Z', 'W', 'M', 'S', 'C', 'D', 'J']);

    let start_pos = 10;
    let num_stacks = 9;
    (data, start_pos, num_stacks)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    let content = fs::read_to_string(filename).expect("Could not read file");
    let data_set: Vec<&str> = content.lines().collect();
    let (_, start_pos, num_stacks) = get_initial_data();
    let moves = &data_set[start_pos..];

    // --- Part 1 ---
    let mut stacks_p1 = get_initial_data().0;
    for move_str in moves {
        let steps: Vec<&str> = move_str.split_whitespace().collect();
        let num: usize = steps[1].parse().unwrap();
        let old: i32 = steps[3].parse().unwrap();
        let new: i32 = steps[5].parse().unwrap();

        for _ in 0..num {
            if let Some(crate_char) = stacks_p1.get_mut(&old).unwrap().pop() {
                stacks_p1.get_mut(&new).unwrap().push(crate_char);
            }
        }
    }

    print!("Part 1: ");
    for pile in 1..=num_stacks {
        // Cast pile (usize) to i32 to match HashMap key type
        print!("{}", stacks_p1.get(&(pile as i32)).unwrap().last().unwrap());
    }
    println!();

    // --- Part 2 ---
    let mut stacks_p2 = get_initial_data().0;
    for move_str in moves {
        let steps: Vec<&str> = move_str.split_whitespace().collect();
        let num: usize = steps[1].parse().unwrap();
        let old: i32 = steps[3].parse().unwrap();
        let new: i32 = steps[5].parse().unwrap();

        let old_stack = stacks_p2.get_mut(&old).unwrap();
        let len = old_stack.len();
        let moved_crates = old_stack.split_off(len - num);
        stacks_p2.get_mut(&new).unwrap().extend(moved_crates);
    }

    print!("Part 2: ");
    for pile in 1..=num_stacks {
        // Cast pile (usize) to i32 to match HashMap key type
        print!("{}", stacks_p2.get(&(pile as i32)).unwrap().last().unwrap());
    }
    println!();
}
