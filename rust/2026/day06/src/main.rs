use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::error::Error;
use std::fs;
use std::process;

/**
 * Finds the "center" of the graph.
 * The center consists of nodes with the minimum eccentricity.
 * Eccentricity is the maximum distance from a node to any other reachable node.
 */
fn find_graph_center(file_path: &str) -> Result<(), Box<dyn Error>> {
    let data = fs::read_to_string(file_path)?;
    let lines = data.lines();

    // Adjacency list: Map of Node -> Set of Neighbors
    let mut adj_list: HashMap<i32, HashSet<i32>> = HashMap::new();

    // Build the graph
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        let parts: Vec<&str> = trimmed.split('-').collect();
        if parts.len() != 2 {
            continue;
        }

        // Parse the left number
        let left_num = match parts[0].trim().parse::<i32>() {
            Ok(n) => n,
            Err(_) => continue,
        };

        // Parse the comma-separated numbers on the right
        let right_nums = parts[1].split(',');
        for r_num_str in right_nums {
            if let Ok(right_num) = r_num_str.trim().parse::<i32>() {
                // Bidirectional connection
                adj_list.entry(left_num).or_default().insert(right_num);
                adj_list.entry(right_num).or_default().insert(left_num);
            }
        }
    }

    let all_nodes: Vec<i32> = adj_list.keys().cloned().collect();
    if all_nodes.is_empty() {
        println!("No valid data found in file.");
        return Ok(());
    }

    // Map to store the maximum distance (eccentricity) for each node
    let mut eccentricities: HashMap<i32, i32> = HashMap::new();

    for &start_node in &all_nodes {
        let mut max_dist = 0;
        let mut distances: HashMap<i32, i32> = HashMap::new();
        let mut queue = VecDeque::new();

        distances.insert(start_node, 0);
        queue.push_back(start_node);

        // Breadth-First Search (BFS) to find distances to all reachable nodes
        while let Some(curr) = queue.pop_front() {
            let dist = distances[&curr];

            if dist > max_dist {
                max_dist = dist;
            }

            if let Some(neighbors) = adj_list.get(&curr) {
                for &neighbor in neighbors {
                    if !distances.contains_key(&neighbor) {
                        distances.insert(neighbor, dist + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
        }
        eccentricities.insert(start_node, max_dist);
    }

    // Find the minimum eccentricity value
    let min_eccentricity = eccentricities.values().cloned().min().unwrap_or(i32::MAX);

    // Find all nodes that have this minimum eccentricity
    let center_nodes: Vec<String> = eccentricities
        .iter()
        .filter(|&(_, &ecc)| ecc == min_eccentricity)
        .map(|(node, _)| node.to_string())
        .collect();

    println!("Minimum maximum distance found: {}", min_eccentricity);
    println!("Key(s) with this distance: {}", center_nodes.join(", "));

    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: cargo run -- <path-to-text-file>");
        process::exit(1);
    }

    if let Err(e) = find_graph_center(&args[1]) {
        eprintln!("An error occurred: {}", e);
        process::exit(1);
    }
}
