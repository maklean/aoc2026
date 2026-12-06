use std::fs;
use std::collections::{HashMap, HashSet};

type Graph = HashMap<i32, HashSet<i32>>;

fn main() {
    let input = fs::read_to_string("input.txt").unwrap();
    let mut graph = build_graph(&input);

    println!("{}", find_middle(&mut graph));
}

fn find_middle(graph: &mut Graph) -> i32 {
    loop {
        let peel_ids: HashSet<i32> = graph
            .iter()
            .filter_map(|(&id, conns)| {
                if conns.len() < 4 {
                    Some(id)
                } else {
                    None
                }
            })
            .collect();
    
        for (_, conns) in graph.iter_mut() {
            conns.retain(|x| !peel_ids.contains(x));
        }

        graph.retain(|k, _| !peel_ids.contains(k));

        if graph.len() == 1 {
            return *graph.iter().next().unwrap().0;
        }
    }
}

fn build_graph(input: &str) -> Graph {
    // id -> connection count
    let mut graph: Graph = HashMap::new();

    for line in input.lines() {
        process_line(line, &mut graph);
    }

    graph
}

fn process_line(line: &str, graph: &mut Graph) {
    let mut line = line.split("-").into_iter();

    let id = line.next().unwrap().parse::<i32>().unwrap();
    let connections = line
        .next()
        .unwrap()
        .split(",")
        .map(|c| c.parse::<i32>().unwrap())
        .collect::<HashSet<i32>>();

    graph.entry(id).or_insert(HashSet::new()).extend(connections.clone());

    for conn in connections {
        graph.entry(conn).or_insert(HashSet::new()).insert(id);
    }
}