use std::collections::HashMap;
use std::fs;

enum Order {
    MostCommon,
    LeastCommon,
}

fn solve(input: &str, order: Order) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();

    for line in input.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let id: u64 = trimmed.parse().expect("Failed to parse ID");
        *counts.entry(id).or_insert(0) += 1
    }

    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();
    
    entries.sort_by(|a, b| match order {
        Order::MostCommon => b.1.cmp(&a.1),
        Order::LeastCommon => a.1.cmp(&b.1),
    });

    entries
        .iter()
        .take(3)
        .map(|(id, _count)| *id)
        .product()
}


fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input file");
    let part1 = solve(&input, Order::MostCommon);
    let part2 = solve(&input, Order::LeastCommon);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
}

