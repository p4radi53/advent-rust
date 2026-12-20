#![allow(dead_code)]
#![allow(unused_variables)]

use std::collections::{HashSet, VecDeque};

#[derive(Debug)]
struct Grid {
    fields: Vec<Vec<char>>,
}

impl Grid {
    // gets indices of all robots
    fn find_robots(&self) -> Vec<(usize, usize)> {
        self.fields
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(x, &c)| c == '@')
                    .map(move |(x, _)| (x, y))
            })
            .collect()
    }

    fn neighbors(&self, field: (usize, usize)) -> Vec<(usize, usize)> {
        const DIRECTIONS: &[(isize, isize); 4] = &[(0, 1), (1, 0), (0, -1), (-1, 0)];

        DIRECTIONS
            .iter()
            .filter_map(|&(dx, dy)| {
                match (
                    field.0.checked_add_signed(dx),
                    field.1.checked_add_signed(dy),
                ) {
                    (Some(x), Some(y)) => Some((x, y)),
                    _ => None,
                }
            })
            .collect::<Vec<_>>()
    }

    fn is_walkable(&self, field: (usize, usize)) -> bool {
        self.fields[field.1][field.0] == '.'
    }

    fn is_shelter(&self, field: (usize, usize)) -> bool {
        self.fields[field.1][field.0] == 'S'
    }

    fn steps_to_shelter(&self, start: (usize, usize)) -> usize {
        self.walk(vec![start], HashSet::from([start]), 0)
    }
    // Broadcast BFS: a state is the positions of all robots together.
    // Each instruction moves every robot that can move in that direction.
    fn steps_to_shelter_all(&self, starts: Vec<(usize, usize)>) -> usize {
        const DIRECTIONS: [(isize, isize); 4] = [(0, 1), (1, 0), (0, -1), (-1, 0)];

        let mut start = starts;
        start.sort(); // robots are interchangeable, so sorted positions identify a state
        let mut visited: HashSet<Vec<(usize, usize)>> = HashSet::from([start.clone()]);
        let mut queue: VecDeque<(Vec<(usize, usize)>, usize)> = VecDeque::from([(start, 0)]);

        while let Some((state, steps)) = queue.pop_front() {
            if self.all_sheltered(&state) {
                return steps;
            }
            for (dx, dy) in DIRECTIONS {
                let mut next: Vec<(usize, usize)> = state
                    .iter()
                    .map(|&(x, y)| {
                        let moved = (x.checked_add_signed(dx), y.checked_add_signed(dy));
                        match moved {
                            (Some(nx), Some(ny)) if self.fields[ny][nx] != '#' => (nx, ny),
                            _ => (x, y), // blocked: robot stays put
                        }
                    })
                    .collect();
                next.sort();
                if visited.insert(next.clone()) {
                    queue.push_back((next, steps + 1));
                }
            }
        }
        panic!("robots can never all reach shelters");
    }

    // every robot on a shelter, and no two robots sharing one
    fn all_sheltered(&self, state: &[(usize, usize)]) -> bool {
        state.iter().all(|&p| self.is_shelter(p)) && state.windows(2).all(|w| w[0] != w[1])
    }

    fn walk(
        &self,
        mut frontier: Vec<(usize, usize)>,
        mut walked: HashSet<(usize, usize)>,
        mut iterations: usize,
    ) -> usize {
        eprintln!("iteration {iterations}, frontier size {}", frontier.len());
        let mut new_frontier: Vec<(usize, usize)> = Vec::new();
        for field in frontier {
            let possible_walks = self.neighbors(field);
            if let Some(&shelter_coordinates) = possible_walks.iter().find(|&&f| self.is_shelter(f))
            {
                return iterations + 1;
            } else {
                new_frontier.extend(possible_walks.iter().filter(|&&x| self.is_walkable(x)));
            }
        }
        new_frontier.retain(|x| !walked.contains(x));
        frontier = new_frontier;
        walked.extend(&frontier);
        iterations += 1;
        self.walk(frontier, walked, iterations)
    }

    fn walk_all(
        &self,
        mut frontier: Vec<Vec<(usize, usize)>>,
        mut walked: Vec<HashSet<(usize, usize)>>,
        mut iterations: usize,
    ) -> usize {
        eprintln!("iteration {iterations}");
        for robot_i in 0..frontier.len() {
            let mut new_frontier: Vec<(usize, usize)> = Vec::new();
            for &field in &frontier[robot_i] {
                let possible_walks = self.neighbors(field);
                if let Some(&shelter_coordinates) =
                    possible_walks.iter().find(|&&f| self.is_shelter(f))
                {
                    return iterations + 1;
                } else {
                    new_frontier.extend(possible_walks.iter().filter(|&&x| self.is_walkable(x)));
                }
            }
            new_frontier.retain(|x| !walked[robot_i].contains(x));
            frontier[robot_i] = new_frontier;
            walked[robot_i].extend(&frontier[robot_i]);
        }
        iterations += 1;
        self.walk_all(frontier, walked, iterations)
    }

    fn parse(text: &str) -> Grid {
        let fields = text.lines().map(|line| line.chars().collect()).collect();
        Grid { fields }
    }
}

use std::fmt;

impl fmt::Display for Grid {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for row in &self.fields {
            writeln!(f, "{}", row.iter().collect::<String>())?;
        }
        Ok(())
    }
}

fn solve_part1(grids: &Vec<Grid>) -> usize {
    grids
        .iter()
        .map(|grid| {
            println!("# Grid - nr of robots {}", grid.find_robots().len());
            println!("{}", grid);
            grid.find_robots()
                .iter()
                .map(|&robot| {
                    let min_shelter_steps = grid.steps_to_shelter(robot);
                    println!("Robot min shelter steps: {}", min_shelter_steps);
                    min_shelter_steps
                })
                .sum::<usize>()
        })
        .product::<usize>()
}

fn solve_part2(grids: &Vec<Grid>) -> usize {
    grids
        .iter()
        .map(|grid| {
            println!("# Grid - nr of robots {}", grid.find_robots().len());
            println!("{}", grid);
            grid.steps_to_shelter_all(grid.find_robots())
        })
        .product::<usize>()
}

fn main() {
    let input = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/10.txt")).expect("couldn't open file");
    let grids: Vec<Grid> = input.split("\n\n").map(Grid::parse).collect();
    let result_part1 = solve_part1(&grids);
    println!("Result of part 1: {}", result_part1);
    let result_part2 = solve_part2(&grids);
    println!("Result of part 2: {}", result_part2);
}
