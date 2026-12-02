use std::fs;
use std::collections::HashMap;

const NUM_WAYPOINTS: i32 = 6;

fn init_waypoint_map(map: &mut HashMap<char, i32>) {
    map.insert('r', 0);
    map.insert('o', 1);
    map.insert('y', 2);
    map.insert('g', 3);
    map.insert('b', 4);
    map.insert('v', 5);
}

fn main() {
    let mut waypoint_map: HashMap<char, i32> = HashMap::new();
    init_waypoint_map(&mut waypoint_map);

    let input = fs::read_to_string("input.txt").unwrap();

    let mut freq_map: HashMap<char, i32> = input
        .chars()
        .into_iter()
        .fold(HashMap::new(), |mut map, c| {
            *map.entry(c).or_insert(0) += 1;
            map
        });

    let mut total_distance = 0;
    let mut curr_waypoint = 'r';

    while freq_map.len() > 0 {
        let (next, dist) = best_endpoint(&mut freq_map, &waypoint_map, curr_waypoint);

        total_distance += dist;
        curr_waypoint = next;
    }

    println!("{}", total_distance)
}

fn best_endpoint(freq_map: &mut HashMap<char, i32>, wp_map: &HashMap<char, i32>, curr: char) -> (char, i32) {
    let waypoints: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let j = wp_map[&curr] as isize;
    for i in 0..6 {
        let idx = (j - i).rem_euclid(NUM_WAYPOINTS as isize) as usize; // going backwards is better for finding longest dist
        let target = waypoints[idx];

        if !freq_map.contains_key(&target) {
            continue;
        }
        
        let dist = dist_to_waypoint(wp_map, curr, target);

        *freq_map.get_mut(&target).unwrap() -= 1;
        if freq_map[&target] == 0 {
            freq_map.remove(&target);
        }

        return (target, dist);
    }

    unreachable!("hopefully.")
}

fn dist_to_waypoint(wp_map: &HashMap<char, i32>, curr: char, target: char) -> i32 {
    let dist = wp_map[&target] - wp_map[&curr];

    if dist > 0 {
        return dist;
    }

    return NUM_WAYPOINTS + dist;
}