use std::collections::HashMap;
use std::env;
use std::fs::read_to_string;

fn main() {
    // Get the filename from command line arguments
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: cargo run <filename>");
        return;
    }
    let filename = &args[1];

    // Read file and split into [["A", "X"], ["B", "Y"], ...]
    let content = read_to_string(filename).expect("Could not read file");
    let data_set: Vec<Vec<String>> = content
        .lines()
        .map(|line| line.trim().split_whitespace().map(|s| s.to_string()).collect())
        .collect();

    // --- Part 1 ---
    let mut play_vals = HashMap::new();
    play_vals.insert("X", 1);
    play_vals.insert("Y", 2);
    play_vals.insert("Z", 3);

    let mut scores_p1 = HashMap::new();
    scores_p1.insert(0, vec![vec!["A", "Z"], vec!["C", "Y"], vec!["B", "X"]]);
    scores_p1.insert(3, vec![vec!["A", "X"], vec!["B", "Y"], vec!["C", "Z"]]);
    scores_p1.insert(6, vec![vec!["C", "X"], vec!["B", "Z"], vec!["A", "Y"]]);

    let mut total_p1 = 0;

    for play in &data_set {
        // total += play_vals[play[1]]
        total_p1 += play_vals.get(play[1].as_str()).unwrap();
        
        // for key in scores: if play in scores[key]: total += key
        for (key, values) in &scores_p1 {
            // Convert the current play (Vec<String>) to a format that can be 
            // compared with the Vec<&str> inside the HashMap
            let play_as_refs: Vec<&str> = play.iter().map(|s| s.as_str()).collect();
            if values.contains(&play_as_refs) {
                total_p1 += key;
            }
        }
    }
    println!("Part 1 Total: {}", total_p1);

    // --- Part 2 ---
    let mut outcome = HashMap::new();
    outcome.insert("X", 0);
    outcome.insert("Y", 3);
    outcome.insert("Z", 6);

    // Nested HashMap: scores[play[0]][play[1]]
    let mut scores_p2 = HashMap::new();
    
    let mut a_map = HashMap::new();
    a_map.insert("X", 3); a_map.insert("Y", 1); a_map.insert("Z", 2);
    
    let mut b_map = HashMap::new();
    b_map.insert("X", 1); b_map.insert("Y", 2); b_map.insert("Z", 3);
    
    let mut c_map = HashMap::new();
    c_map.insert("X", 2); c_map.insert("Y", 3); c_map.insert("Z", 1);
    
    scores_p2.insert("A", a_map);
    scores_p2.insert("B", b_map);
    scores_p2.insert("C", c_map);

    let mut total_p2 = 0;

    for play in &data_set {
        // total += outcome[play[1]]
        total_p2 += outcome.get(play[1].as_str()).unwrap();
        
        // total += scores[play[0]][play[1]]
        let move_score = scores_p2.get(play[0].as_str()).unwrap().get(play[1].as_str()).unwrap();
        total_p2 += move_score;
    }
    println!("Part 2 Total: {}", total_p2);
}
