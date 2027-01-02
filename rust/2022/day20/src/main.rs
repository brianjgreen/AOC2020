use std::env;
use std::fs;

struct Node {
    val: i32,
    seq: usize,
    next: usize,
    prev: usize,
}

fn main() {
    // Get filename from command line
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    let filename = &args[1];

    // Read file and parse to integers
    let content = fs::read_to_string(filename).expect("Could not read file");
    let data_set: Vec<i32> = content
        .lines()
        .filter_map(|l| l.trim().parse::<i32>().ok())
        .collect();

    let num_nodes = data_set.len();
    let mut nodes = Vec::with_capacity(num_nodes);

    // Build the circular linked list using indices
    for (i, &val) in data_set.iter().enumerate() {
        nodes.push(Node {
            val,
            seq: i,
            next: (i + 1) % num_nodes,
            prev: if i == 0 { num_nodes - 1 } else { i - 1 },
        });
    }

    let mut this_node_idx = 0;

    // Process nodes in order of their original sequence
    for target_seq in 0..num_nodes {
        // While this_node.seq != num_nodes: this_node = this_node.next_node
        while nodes[this_node_idx].seq != target_seq {
            this_node_idx = nodes[this_node_idx].next;
        }

        let val = nodes[this_node_idx].val;
        if val > 0 {
            for _ in 0..val {
                // Python: L T S R -> L S T R
                let left_node = nodes[this_node_idx].prev;
                let swap_node = nodes[this_node_idx].next;
                let right_node = nodes[swap_node].next;

                nodes[left_node].next = swap_node;
                nodes[swap_node].prev = left_node;
                nodes[swap_node].next = this_node_idx;
                nodes[this_node_idx].prev = swap_node;
                nodes[this_node_idx].next = right_node;
                nodes[right_node].prev = this_node_idx;
            }
        } else if val < 0 {
            for _ in 0..val.abs() {
                // Python: L S T R -> L T S R
                let swap_node = nodes[this_node_idx].prev;
                let left_node = nodes[swap_node].prev;
                let right_node = nodes[this_node_idx].next;

                nodes[left_node].next = this_node_idx;
                nodes[right_node].prev = swap_node;
                nodes[this_node_idx].prev = left_node;
                nodes[this_node_idx].next = swap_node;
                nodes[swap_node].next = right_node;
                nodes[swap_node].prev = this_node_idx;
            }
        }
    }

    // Find the node with value 0
    let mut zero_node_idx = 0;
    while nodes[zero_node_idx].val != 0 {
        zero_node_idx = nodes[zero_node_idx].next;
    }

    let mut current_idx = zero_node_idx;
    let mut total = 0;

    // Find values 1000, 2000, and 3000 steps forward
    for _ in 0..3 {
        for _ in 0..1000 {
            current_idx = nodes[current_idx].next;
        }
        total += nodes[current_idx].val;
    }

    println!("{}", total);
}
