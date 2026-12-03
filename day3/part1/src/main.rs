use std::fs;

type Grid = Vec<Vec<char>>;

const TREE: char = '#';

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();

    let grid: Grid  = input
        .lines()
        .into_iter()
        .fold(Vec::new(), |mut v, r| {
            v.push(r.chars().collect());
            v
        });
    
    let rows = grid.len();
    let cols = grid[0].len();

    let mut num_squares = 0;

    for r in 0..rows {
        for c in 0..cols {
            let e = grid[r][c];

            if e != TREE {
                continue;
            }

            for w in 1..cols {
                if is_square(&grid, r, c, w) {
                    num_squares += 1;
                }
            }
        }
    }
    println!("{}", num_squares)
}

fn in_bounds(grid: &Grid, r: usize, c: usize) -> bool {
    r < grid.len() && c < grid[0].len()
}

fn is_square(grid: &Grid, top_left_r: usize, top_left_c: usize, w: usize) -> bool {
    let directions = [(0, 1), (1, 1), (1, 0)];

    for (dr, dc) in directions {
        let r = top_left_r + (dr * w);
        let c = top_left_c + (dc * w);

        if !in_bounds(grid, r, c) {
            return false;
        }

        if grid[r][c] != TREE {
            return false;
        }
    }

    true
}