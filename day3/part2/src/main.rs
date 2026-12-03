use std::fs;

type Grid = Vec<Vec<char>>;
type DirectionVector = (isize, isize); // (dr, dc)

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
    
    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;

    let mut num_squares = 0;

    for r in 0..rows {
        for c in 0..cols {
            if grid[r as usize][c as usize] != TREE {
                continue;
            }

            for dr in -(rows-1)..rows {
                for dc in -(cols-1)..cols {
                    if (dr, dc) == (0, 0) {
                        continue;
                    }

                    if is_square(&grid, r, c, (dr, dc)) {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    // it might be slow, but this still works...
    println!("{}", num_squares / 4)
}

fn in_bounds(grid: &Grid, r: isize, c: isize) -> bool {
    let m = grid.len() as isize;
    let n = grid[0].len() as isize;

    r >= 0 && r < m && c >= 0 && c < n
}

fn is_square(grid: &Grid, start_r: isize, start_c: isize, mut dv: DirectionVector) -> bool {
    let mut curr_r = start_r;
    let mut curr_c = start_c;

    for _ in 0..3 {
        let r = curr_r + dv.0;
        let c = curr_c + dv.1;

        if !in_bounds(grid, r, c) || grid[r as usize][c as usize] != TREE {
            return false;
        }

        dv = (dv.1, -dv.0); // rotation
        
        curr_r = r;
        curr_c = c;
    }
    
    true
}