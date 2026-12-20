use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufRead, BufReader};

const N_VERTICES: usize = 4;

struct Graph {
    edges: HashMap<u32, HashSet<u32>>,
}

impl Graph {
    fn parse(input: impl BufRead) -> Self {
        let mut edges: HashMap<u32, HashSet<u32>> = HashMap::new();
        for line in input.lines() {
            let line = line.expect("couldn't read line");
            let (node, connections) = line.split_once('-').unwrap();
            let node: u32 = node.trim().parse().expect("not a number");
            for n in connections
                .split(',')
                .map(|x| x.trim().parse::<u32>().expect("not a number"))
            {
                edges.entry(node).or_default().insert(n);
                edges.entry(n).or_default().insert(node); // back mapping
            }
        }
        Graph { edges }
    }

    fn neighbors(&self, node: u32) -> &HashSet<u32> {
        &self.edges[&node]
    }

    fn corners(&self) -> [u32; N_VERTICES] {
        self.edges
            .iter()
            .filter(|(_, n)| n.len() == 2)
            .map(|(k, _)| *k)
            .collect::<Vec<_>>()
            .try_into()
            .expect("expected exactly 4 vertices with 2 connections")
    }
}

struct Walkers<const N: usize> {
    frontier: [Vec<u32>; N],
    // node -> number of steps it took this walker to reach it
    distances: [HashMap<u32, u32>; N],
    steps: u32,
}

impl<const N: usize> Walkers<N> {
    fn new(start: [u32; N]) -> Self {
        Walkers {
            frontier: start.map(|v| vec![v]),
            distances: start.map(|v| HashMap::from([(v, 0)])),
            steps: 0,
        }
    }

    // a single walk for all spawners
    fn step(&mut self, graph: &Graph) {
        self.steps += 1;
        for i in 0..N {
            let old_frontier = std::mem::take(&mut self.frontier[i]);
            for node in old_frontier {
                for &next in graph.neighbors(node) {
                    // new unwalked field - record distance and add to new frontier
                    if !self.distances[i].contains_key(&next) {
                        self.distances[i].insert(next, self.steps);
                        self.frontier[i].push(next);
                    }
                }
            }
        }
    }

    fn is_done(&self) -> bool {
        self.frontier.iter().all(|f| f.is_empty())
    }

    fn has_walked(&self, walker: usize, node: u32) -> bool {
        self.distances[walker].contains_key(&node)
    }

    // a node every walker has reached
    fn common_node(&self) -> Option<u32> {
        self.distances[0]
            .keys()
            .copied()
            .find(|n| self.distances[1..].iter().all(|d| d.contains_key(n)))
    }
}

struct CentreInfo {
    middle_point: u32,
    adjacent_corners: [[u32; 2]; 2],
}

fn find_center(graph: &Graph, corners: [u32; N_VERTICES]) -> CentreInfo {
    let mut walkers = Walkers::new(corners);
    loop {
        walkers.step(graph);

        // Stop the walkers when they reach the middle
        if let Some(middle_point) = walkers.common_node() {
            let adjacent_corners: [[u32; 2]; 2] = corners[1..]
                .iter()
                .copied()
                .filter(|&c| walkers.has_walked(0, c))
                .map(|c| [corners[0], c])
                .collect::<Vec<_>>()
                .try_into()
                .unwrap();

            return CentreInfo {
                middle_point,
                adjacent_corners,
            };
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: u32,
    y: u32,
}

fn coordinates(graph: &Graph, pair: [u32; 2]) -> HashMap<u32, Point> {
    let mut walkers = Walkers::new(pair);
    while !walkers.is_done() {
        walkers.step(graph);
    }
    // walkers.distances[0][&node] and walkers.distances[1][&node]
    // are the node's distances from the two corners -> your x/y math goes here

    let mut field: HashMap<u32, Point> = HashMap::new();
    let distance_between_corners = 40;
    for node in graph.edges.keys() {
        let d1 = walkers.distances[0][&node];
        let d2 = walkers.distances[1][&node];
        field.insert(
            *node,
            Point {
                x: d1 - (d1 + d2 - distance_between_corners) / 2,
                y: (d1 + d2 - distance_between_corners) / 2,
            },
        );
        if node == &1 {
            println!("{} {}", d1, d2);
        }
    }

    field
}

fn main() {
    let input = BufReader::new(File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/input/6.txt")).expect("couldn't open file"));
    let graph = Graph::parse(input);
    let corners = graph.corners();
    let CentreInfo {
        middle_point,
        adjacent_corners,
    } = find_center(&graph, corners);
    println!("Part 1 result - the id of the middle node: {middle_point}");

    // choose only one pair - we don't need the other one
    let coords = coordinates(&graph, adjacent_corners[0]);
    // println!("{:?}", coords);
    println!("1: {:?}", coords[&1]);

    // we have to match against these ones
    // 1 = (47,30)
    let transforms: [fn(i32, i32) -> (i32, i32); 8] = [
        |x, y| (x, y),
        |x, y| (y, x),
        |x, y| (-x, y),
        |x, y| (y, -x),
        |x, y| (x, -y),
        |x, y| (-y, x),
        |x, y| (-x, -y),
        |x, y| (-y, -x),
    ];

    for tr in transforms {
        let p1 = &coords[&1];
        let p2 = &coords[&2];
        let p3 = &coords[&3];
        let (l1, l2, l3) = (
            tr(p1.x as i32, p1.y as i32),
            tr(p2.x as i32, p2.y as i32),
            tr(p3.x as i32, p3.y as i32),
        );
        // real positions of lights 1, 2, 3
        let (r1, r2, r3) = ((47, 30), (29, 59), (56, 35));

        // steps between lights don't change with a shift, so they must match
        let step = |a: (i32, i32), b: (i32, i32)| (b.0 - a.0, b.1 - a.1);
        if step(l1, l2) == step(r1, r2) && step(l1, l3) == step(r1, r3) {
            // shift that moves light 1 onto its real position
            let (dx, dy) = (r1.0 - l1.0, r1.1 - l1.1);
            let p = &coords[&2026];
            let (x, y) = tr(p.x as i32, p.y as i32);
            println!("result {},{}", x + dx, y + dy);
        }
    }
}
