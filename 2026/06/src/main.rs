use aoc_base::Point;
use petgraph::algo::dijkstra::dijkstra;
use petgraph::graph::UnGraph;
use petgraph::visit::NodeIndexable;
use petgraph::{Graph, Undirected};
use std::collections::HashMap;
use std::collections::HashSet;

fn main() {
    let input = aoc_base::read_input();
    let mut edges = vec![];
    let mut nodes = HashMap::new();

    for line in input.lines() {
        let sep = line.chars().position(|c| c == '-').unwrap();
        let id = line[..sep].parse::<u32>().unwrap();

        let connected = line[sep + 1..]
            .split(",")
            .map(|s| s.parse::<u32>().unwrap())
            .collect::<HashSet<u32>>();

        nodes
            .entry(id)
            .and_modify(|n: &mut HashSet<u32>| {
                connected.iter().for_each(|&c| {
                    n.insert(c);
                })
            })
            .or_insert(connected.clone());

        for &id2 in &connected {
            nodes.entry(id2).or_insert(HashSet::new()).insert(id);
        }

        for c in connected {
            edges.push((id, c));
        }
    }

    let graph = UnGraph::<(), u32>::from_edges(edges);

    let mut distances = vec![];
    for n in graph.node_indices() {
        let d = dijkstra(&graph, n, None, |_| 1);
        distances.push((n, d.iter().map(|(_, c)| c).sum::<u32>()));
    }
    distances.retain(|c| c.1 != 0);
    distances.sort_by(|a, b| a.1.cmp(&b.1));

    println!("Part 1: {:?}", distances[0]);

    let mut extra_points = HashMap::new();

    for node in 1..=2026 {
        let res = triangulate(&graph, 2026, &extra_points);
        if res.len() == 1 {
            println!("Part 2: {},{}", res[0].r, res[0].c);
            break;
        }

        let res = triangulate(&graph, node, &extra_points);
        if res.len() == 1 {
            extra_points.insert(res[0], node);
        }
    }
}

fn dist(graph: &Graph<(), u32, Undirected>, start: u32, end: u32) -> u32 {
    dijkstra(graph, start.into(), Some(end.into()), |_| 1)
        .get(&graph.from_index(end as usize))
        .unwrap()
        .clone()
}

fn triangulate(
    graph: &Graph<(), u32, Undirected>,
    target: u32,
    extra_coords: &HashMap<Point, u32>,
) -> Vec<Point> {
    let mut coords = HashMap::from([
        (Point::new(47, 30), dist(graph, 1, target)),
        (Point::new(29, 59), dist(graph, 2, target)),
        (Point::new(56, 35), dist(graph, 3, target)),
    ]);
    let mut points = vec![];

    for (p, node) in extra_coords {
        coords.insert(*p, dist(graph, *node, target));
    }

    for r in 0..1000 {
        for c in 0..1000 {
            let p = Point::new(r, c);

            if coords
                .iter()
                .all(|(c, d)| c.manhattan_distance(&p) == *d as usize)
            {
                points.push(p);
            }
        }
    }

    points
}
