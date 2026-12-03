use std::fs;

fn main() {
    let input = fs::read_to_string("input.txt").expect("File not found");
    let grid: Vec<Vec<bool>> = input.lines().map(|line| line.chars().map(|ch| ch == '#').collect()).collect();
    let rows_length = grid.len();
    let cols_length = grid[0].len();
    let mut count = 0;
    for row in 0..rows_length -1 {
        for col in 0..cols_length -1 {
            if grid[row][col] {
                let max_d = (rows_length - 1 - row).min(cols_length - 1 - col);
                for d in 1..=max_d {
                    if grid[row + d][col] && grid[row][col + d] && grid[row + d][col + d] {
                        count += 1;
                    }
                }
            }
        }
    }
    println!("Result is {}", count);
    println!("Result is {}", part_2(&grid));
}

fn part_2(grid: &Vec<Vec<bool>>) -> usize {
    let mut count = 0;
    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    let mut trees: Vec<(isize, isize)> = Vec::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r as usize][c as usize] {
                trees.push((r as isize, c as isize));
            }
        }
    }

    for (r, c) in &trees {
        for (r2, c2) in &trees {
            let down = r2 - r;
            let right = c2 - c;

            if down < 0 || right <= 0 {
                continue;
            }

            let c_row = r2 + right;
            let c_col = c2 - down;
            let d_row = r + right;
            let d_col = c - down;

            if is_tree(grid, rows, cols, c_row, c_col) && is_tree(grid, rows, cols, d_row, d_col) {
                count += 1;
            }
        }
    }

    return count;
}

fn is_tree(grid: &Vec<Vec<bool>>, rows: isize, cols: isize, r:isize, c:isize) -> bool {
    r >= 0 && r < rows && c >= 0 && c < cols && grid[r as usize][c as usize]
}