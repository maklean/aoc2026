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

    let mut total_distance = 0;
    let mut curr_waypoint = 'r';

    for target in input.chars() {
        total_distance += dist_to_waypoint(&waypoint_map, curr_waypoint, target);
        curr_waypoint = target;
    }

    println!("{}", total_distance)
}

fn dist_to_waypoint(wp_map: &HashMap<char, i32>, curr: char, target: char) -> i32 {
    let dist = wp_map[&target] - wp_map[&curr];

    if dist > 0 {
        return dist;
    }

    return NUM_WAYPOINTS + dist;
}
