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

fn calc_disk_chksum(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(_) => return,
    };

    let mut disk_img: Vec<i32> = Vec::new();
    let mut unfrag_image: Vec<Vec<i32>> = Vec::new();

    for line in lines {
        let mut free_space = false;
        let mut block = 0;
        for sector in line.chars() {
            // Convert char digit to integer
            let num = sector.to_digit(10).unwrap_or(0) as i32;
            let mut unfrag = Vec::new();
            
            if free_space {
                free_space = false;
                for _ in 0..num {
                    disk_img.push(-1);
                    unfrag.push(-1);
                }
            } else {
                free_space = true;
                for _ in 0..num {
                    disk_img.push(block);
                    unfrag.push(block);
                }
                block += 1;
            }
            unfrag_image.push(unfrag);
        }
    }

    // --- Part 1 Logic ---
    let mut free_space_found = true;
    let target = -1;
    while free_space_found {
        free_space_found = false;
        let mut next_free = -1;
        
        for (i, &num) in disk_img.iter().enumerate() {
            if num == target {
                next_free = i as i32;
                free_space_found = true;
                break;
            }
        }

        if !free_space_found {
            break;
        }

        // Pop from end and put into the first free slot
        if let Some(last_val) = disk_img.pop() {
            disk_img[next_free as usize] = last_val;
        }
    }

    let mut total: i64 = 0;
    for (i, &num) in disk_img.iter().enumerate() {
        total += (i as i64) * (num as i64);
    }
    println!("{} total: {}", filename, total);

    // --- Part 2 Logic ---
    // We use a mutable copy of unfrag_image because we are modifying it
    let mut unfrag_image_p2 = unfrag_image; 
    
    for i in (0..unfrag_image_p2.len()).rev() {
        if unfrag_image_p2[i].is_empty() || unfrag_image_p2[i][0] == -1 {
            continue;
        }
        
        for j in 0..i {
            let mut num_free = 0;
            for &k in &unfrag_image_p2[j] {
                if k == -1 {
                    num_free += 1;
                }
            }
            
            if num_free >= unfrag_image_p2[i].len() {
                let mut f = 0;
                for k in 0..unfrag_image_p2[i].len() {
                    while unfrag_image_p2[j][f] != -1 {
                        f += 1;
                    }
                    unfrag_image_p2[j][f] = unfrag_image_p2[i][k];
                    unfrag_image_p2[i][k] = -1;
                }
                break;
            }
        }
    }

    let mut counter: i64 = 0;
    let mut p2_total: i64 = 0;
    for i in unfrag_image_p2 {
        for j in i {
            if j == -1 {
                counter += 1;
                continue;
            }
            p2_total += counter * (j as i64);
            counter += 1;
        }
    }
    println!("{} P2 total: {}", filename, p2_total);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }

    let filename = &args[1];
    calc_disk_chksum(filename);
}
