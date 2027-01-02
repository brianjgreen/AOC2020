use std::collections::HashSet;
use std::env;
use std::fs;

fn solve(data: &str, window_size: usize) -> usize {
    let mut found_it = false;
    let mut pos = 0;
    let mut first_marker = 0;
    
    // Convert string to Vec<char> to allow Python-style slicing [pos : pos + size]
    let chars: Vec<char> = data.chars().collect();

    while !found_it {
        // Python: signal = data[pos : pos + window_size]
        let signal = &chars[pos..pos + window_size];
        
        // Python: freq = Counter(signal)
        // We use a HashSet to count unique characters
        let mut freq = HashSet::new();
        for &c in signal {
            freq.insert(c);
        }

        // Python: if len(freq) == len(signal):
        if freq.len() == signal.len() {
            found_it = true;
            first_marker = pos + window_size;
        }
        pos += 1;
    }
    first_marker
}

fn main() {
    // Get filename from command line
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    // Read file and get the first line (mirroring data_set[0])
    let content = fs::read_to_string(filename).expect("Could not read file");
    let data = content.trim(); 

    // Part 1: window size 4
    let result1 = solve(data, 4);
    println!("Part 1: {}", result1);

    // Part 2: window size 14
    let result2 = solve(data, 14);
    println!("Part 2: {}", result2);
}
