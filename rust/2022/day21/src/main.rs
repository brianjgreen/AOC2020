use std::collections::HashMap;
use std::env;
use std::fs;

// This function performs the recursive math evaluation
fn get_val(monkey: &str, howl: &HashMap<String, Vec<String>>) -> i64 {
    let oper = &howl[monkey];

    // If the operation is just a single value, it's a constant
    if oper.len() == 1 {
        return oper[0].parse::<i64>().expect("Expected a number");
    }

    // Otherwise, it's a recursive expression: val_1 math val_2
    let val_1 = get_val(&oper[0], howl);
    let math = &oper[1];
    let val_2 = get_val(&oper[2], howl);

    match math.as_str() {
        "+" => val_1 + val_2,
        "-" => val_1 - val_2,
        "*" => val_1 * val_2,
        "/" => val_1 / val_2,
        _ => panic!("UNKNOWN OPERATOR {}!!!", math),
    }
}

// This function mirrors the Part 2 logic where the root is an equality check
fn get_val_bool(monkey: &str, howl: &HashMap<String, Vec<String>>) -> bool {
    let oper = &howl[monkey];

    if oper.len() == 1 {
        return false; // Constants can't be "true" in the context of an equation
    }

    let val_1 = get_val(&oper[0], howl);
    let math = &oper[1];
    let val_2 = get_val(&oper[2], howl);

    if math == "=" {
        // Python: if val_2 > val_1: return True
        return val_2 >= val_1;
    }
    
    // For any other operator, we treat it as a standard math value
    // (Though in your Part 2, only the root is changed to '=')
    false 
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

    let mut howl: HashMap<String, Vec<String>> = HashMap::new();

    for monkey in data_set {
        let parts: Vec<&str> = monkey.split(": ").collect();
        let name = parts[0].to_string();
        let oper: Vec<String> = parts[1].split_whitespace().map(|s| s.to_string()).collect();
        howl.insert(name, oper);
    }

    // --- Part 1 ---
    println!("Part 1: {}", get_val("root", &howl));

    // --- Part 2 ---
    // Modify root operator to "="
    if let Some(root_oper) = howl.get_mut("root") {
        root_oper[1] = "=".to_string();
    }

    let mut counter: i64 = 3699945350000;
    
    // We use a loop to find the value of 'humn' that satisfies the root equation
    // Note: In Rust, we must modify the map, then pass it to the evaluator
    loop {
        if let Some(humn_oper) = howl.get_mut("humn") {
            humn_oper[0] = counter.to_string();
        }

        if get_val_bool("root", &howl) {
            break;
        }
        counter += 1;
    }

    println!("Part 2 Result: {}", counter);
}
