use std::cmp::min;
use std::fs;
use std::collections::HashSet;

const UNKNOWN: char = '?';

fn main() {
    let input = fs::read_to_string("input.txt")
        .unwrap()
        .replace(['\n', '\r'], ""); // part 2 is just removing the newlines

    let mut req_instr = 0;

    for line in input.lines() {
        req_instr += count_req_instr(line);
    }

    println!("{}", req_instr)
}

fn count_req_instr(barcode: &str) -> i32 {
    let mut k = 1;

    while !is_valid_k(k, barcode) {
        k += 1;
    }

    return k;
}

fn is_valid_k(k: i32, barcode: &str) -> bool {
    let k = k as usize;

    let mut rows: Vec<HashSet<char>> = vec![HashSet::new(); min(k, barcode.len())];

    for (i, c) in barcode.chars().enumerate() {
        if c == UNKNOWN {
            continue;
        }

        let row = &mut rows[i % k];
        
        // check if c is the only distinct character in its group
        if row.len() > 0 && !row.contains(&c) {
            return false;
        }

        row.insert(c);
    }

    true
}