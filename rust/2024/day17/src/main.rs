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

fn get_combo_operand(operand: i32, a: i32, b: i32, c: i32) -> i32 {
    match operand {
        0..=3 => operand, // Combo operands 0 through 3 represent literal values 0 through 3.
        4 => a,           // Combo operand 4 represents the value of register A.
        5 => b,           // Combo operand 5 represents the value of register B.
        6 => c,           // Combo operand 6 represents the value of register C.
        _ => {
            println!("INVALID OPERAND!!!");
            -1
        }
    }
}

fn run_program(filename: &str) {
    let lines = match read_file_lines(filename) {
        Ok(l) => l,
        Err(_) => return,
    };

    let mut reg_a = 0;
    let mut reg_b = 0;
    let mut reg_c = 0;
    let mut ip = 0;
    let mut program: Vec<i32> = Vec::new();

    for line in lines {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.is_empty() {
            continue;
        }
        
        // Get the last word of the line (the value)
        let data = fields.last().unwrap();
        
        if line.contains("Register A") {
            reg_a = data.parse().unwrap_or(0);
        } else if line.contains("Register B") {
            reg_b = data.parse().unwrap_or(0);
        } else if line.contains("Register C") {
            reg_c = data.parse().unwrap_or(0);
        } else if line.contains("Program") {
            // Split comma separated values and parse them as i32
            program = data.split(',')
                          .map(|s| s.parse::<i32>().unwrap_or(0))
                          .collect();
        }
    }

    println!("a: {} b: {} c: {} ip: {} prog: {:?}", reg_a, reg_b, reg_c, ip, program);
    let mut output: Vec<i32> = Vec::new();

    while ip >= 0 && (ip as usize) < program.len() {
        // In the Go code, program[ip+1] is the operand
        let operand = program[(ip + 1) as usize];
        let combo = get_combo_operand(operand, reg_a, reg_b, reg_c);

        match program[ip as usize] {
            0 => {
                // The adv instruction (opcode 0) performs division.
                // Numerator is A, Denominator is 2^combo.
                reg_a /= 2_i32.pow(combo as u32);
            }
            1 => {
                // The bxl instruction (opcode 1) XORs B and literal operand.
                reg_b ^= operand;
            }
            2 => {
                // The bst instruction (opcode 2) stores combo mod 8 in B.
                reg_b = combo % 8;
            }
            3 => {
                // The jnz instruction (opcode 3) jumps if A != 0.
                if reg_a != 0 {
                    // Go logic: ip = operand - 2 (because ip += 2 happens at the end)
                    ip = operand - 2;
                }
            }
            4 => {
                // The bxc instruction (opcode 4) XORs B and C.
                reg_b ^= reg_c;
            }
            5 => {
                // The out instruction (opcode 5) outputs combo mod 8.
                output.push(combo % 8);
            }
            6 => {
                // The bdv instruction (opcode 6) performs division, stores result in B.
                reg_b = reg_a / 2_i32.pow(combo as u32);
            }
            7 => {
                // The cdv instruction (opcode 7) performs division, stores result in C.
                reg_c = reg_a / 2_i32.pow(combo as u32);
            }
            _ => println!("Unknown opcode: {}", program[ip as usize]),
        }
        ip += 2;
    }

    // Format output as comma separated values
    let out_str: String = output.iter()
                                .map(|n| n.to_string())
                                .collect::<Vec<String>>()
                                .join(",");
    println!("{} {}", filename, out_str);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        println!("Usage: {} <filename>", args[0]);
        return;
    }
    run_program(&args[1]);
}
