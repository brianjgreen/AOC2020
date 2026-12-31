use std::env;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

// Equivalent to readFileLines
fn read_file_lines(filename: &str) -> io::Result<Vec<String>> {
    let path = Path::new(filename);
    let file = File::open(path)?;
    let reader = io::BufReader::new(file);

    let mut lines = Vec::new();
    for line in reader.lines() {
        lines.push(line?);
    }
    Ok(lines)
}

// Equivalent to generatePermutations
fn generate_permutations(n: usize) -> Vec<Vec<i32>> {
    if n == 1 {
        return vec![vec![0], vec![1], vec![2]];
    }

    let mut result = Vec::new();
    let sub_perms = generate_permutations(n - 1);
    for perm in sub_perms {
        for digit in [0, 1, 2] {
            let mut new_perm = vec![digit];
            new_perm.extend(perm.clone());
            result.push(new_perm);
        }
    }
    result
}

// Changed signature to use i64 for answer and values
fn is_cat_form_eq(answer: i64, values: &[i64]) -> bool {
    let mut is_equal = false;
    let n_minus_1 = values.len() - 1;
    
    if n_minus_1 == 0 {
        return values[0] == answer;
    }

    let permu = generate_permutations(n_minus_1);
    for p in permu {
        if is_equal {
            break;
        }
        let mut subtotal: i64 = values[0]; // Use i64 for calculation
        for (n, &j) in p.iter().enumerate() {
            let next_val = values[n + 1];
            if j == 0 {
                subtotal *= next_val;
            } else if j == 1 {
                subtotal += next_val;
            } else {
                // Concat logic
                let s = format!("{}{}", subtotal, next_val);
                subtotal = s.parse::<i64>().unwrap_or(0);
            }
        }

        if subtotal == answer {
            is_equal = true;
            break;
        }
    }
    is_equal
}

// Changed signature to use i64 for answer and values
fn is_form_eq(answer: i64, values: &[i64]) -> bool {
    let mut is_equal = false;
    let n_minus_1 = values.len() - 1;
    
    let permu = 1 << n_minus_1; 
    
    for i in 0..permu {
        if is_equal {
            break;
        }
        let mut sub_total: i64 = values[0]; // Use i64 for calculation
        for j in 0..n_minus_1 {
            if (i >> j) & 1 == 1 {
                sub_total *= values[j + 1];
            } else {
                sub_total += values[j + 1];
            }
        }
        if sub_total == answer {
            is_equal = true;
            break;
        }
    }
    is_equal
}

// Changed total variables to i64
fn sum_cal(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(_) => return,
    };

    let mut total: i64 = 0;
    let mut p2_total: i64 = 0;

    for line in lines {
        let parts: Vec<&str> = line.split(':').collect();
        if parts.len() < 2 {
            continue;
        }

        // Parse inputs as i64 to prevent overflow
        let answer: i64 = parts[0].trim().parse().unwrap_or(0);
        let values: Vec<i64> = parts[1]
            .split_whitespace()
            .map(|v| v.parse::<i64>().unwrap_or(0))
            .collect();

        if is_form_eq(answer, &values) {
            total += answer;
            p2_total += answer;
        } else if is_cat_form_eq(answer, &values) {
            p2_total += answer;
        }
    }

    println!("{} total {}", filename, total);
    println!("{} P2 total {}", filename, p2_total);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }

    let target_file = &args[1];
    sum_cal(target_file);
}
