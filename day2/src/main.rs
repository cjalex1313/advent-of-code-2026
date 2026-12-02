use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("Failed to read input file");
    let mut result: usize = 0;
    let mut current: char = 'r';
    let mut counts = [0usize; 6];
    for waypoint in input.trim().chars() {
        counts[color_index(waypoint)] += 1;
        let current_index = color_index(current);
        let next_index = color_index(waypoint);
        result += step_distance(current_index, next_index);
        current = waypoint;
    }
    println!("{}", result);

    let order = [0, 5, 4, 3, 2, 1];
    let mut total = 0;
    let mut current = 0;

    for target in order {
        let count = counts[target];
        if count == 0 {
            continue;
        }

        // First move goes from `current` to `target`; the rest are same-color jumps of 6
        total += step_distance(current, target) + (count - 1) * 6;
        current = target;
    }

    println!("{}", total);
}

fn color_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected waypoint: {c}"),
    }
}

fn step_distance(from: usize, to: usize) -> usize {
    let dist = if to > from {
        to - from
    } else {
        6 + to - from
    };
    dist
}