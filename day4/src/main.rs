use std::fs;
use std::collections::HashMap;
fn main() {
    let input = fs::read_to_string("input.txt").expect("File not found");

    let mut result = 0;

    for line in input.lines() {
        result += find_min_instructions(line);
    }

    let line2: String = input.lines().map(str::trim).collect();
    let result2 = find_min_instructions(&line2);

    println!("{}", result);
    println!("{}", result2);
}

fn find_min_instructions(barcode: &str) -> i32 {
    for p in 1..barcode.len() {

        let mut groups: HashMap<usize, char> = HashMap::new();
        let mut valid = true;
        for (index, instruction) in barcode.chars().enumerate() {
            if instruction == '?' {
                continue;
            }
            let remainder = index % p;
            if let Some(&existing) = groups.get(&remainder) {
                if existing != instruction {
                    valid = false;
                    break;
                }
            } else {
                groups.insert(remainder, instruction);
            }
        }
        if valid {
            return p as i32;
        }
    }
    barcode.len() as i32
}
