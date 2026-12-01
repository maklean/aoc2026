use std::collections::BinaryHeap;
use std::fs;
use std::io;
use std::collections::HashMap;

fn main() -> io::Result<()> {
    let input = fs::read_to_string("input.txt")?;

    let mut freq_map: HashMap<u64, i64> = HashMap::new();

    for line in input.lines() {
        *freq_map
            .entry(line.parse().unwrap())
            .or_insert(0) -= 1; // literally the only thing I have to change
    }

    let mut most_freq: BinaryHeap<(i64, u64)> = freq_map.into_iter()
        .map(|entry| (entry.1, entry.0))
        .collect();
    
    let mut prod = 1;

    for _ in 0..3 {
        let (_, id) = most_freq.pop().unwrap();
        prod *= id;
    }

    println!("{}", prod);

    Ok(())
}
