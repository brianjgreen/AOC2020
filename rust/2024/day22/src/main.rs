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

fn sum_buyer_secrets(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let mut total: i64 = 0;
    let max_secrets = 2000;

    for line in lines {
        // Parse the secret number from the line
        let mut secret = match line.trim().parse::<i64>() {
            Ok(num) => num,
            Err(_) => continue,
        };

        let mut counter = max_secrets;
        while counter > 0 {
            // Step 1: Multiply by 64, Mix, Prune
            let mut result = secret * 64;
            secret ^= result;
            secret %= 16777216;

            // Step 2: Divide by 32, Mix, Prune
            result = secret / 32;
            secret ^= result;
            secret %= 16777216;

            // Step 3: Multiply by 2048, Mix, Prune
            result = secret * 2048;
            secret ^= result;
            secret %= 16777216;

            counter -= 1;
        }
        total += secret;
    }

    println!("{} {}", filename, total);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }

    let filename = &args[1];
    sum_buyer_secrets(filename);
}
