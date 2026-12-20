use std::collections::{HashMap, HashSet};

use super::DaySolver;

pub struct Day10Solver;

impl DaySolver for Day10Solver {
    fn part_one(&self, contents: &str) -> String {
        let matrix = parse_to_matrix(contents);

        let trailheads = find_trailheads(&matrix);

        dbg!(matrix);
        print!("{}", trailheads.len());
        "hell".to_string()
    }
    fn part_two(&self, contents: &str) -> String {
        "hello".to_string()
    }
    fn day_number(&self) -> i32 {
        10
    }
}

fn directions() -> [(i32, i32); 4] {
    [(1, 0), (0, 1), (-1, 0), (0, -1)]
}

fn walk(trailhead: (usize, usize), matrix: &Matrix<usize>) {
    let (x, y) = trailhead;

    let mut visited_places: HashSet<(usize, usize)> = HashSet::new();

    visited_places.insert(trailhead);

    for (dx, dy) in directions() {
        let x2 = x as i32 + dx;
        let y2 = y as i32 + dy;

        if x2 < 0 || x2 > 50 || y2 < 0 || y2 > 50 {
            continue;
        }

        if matrix[x2 as usize][y2 as usize] == matrix[x][y] + 1 {
            println!("found");
            if visited_places.contains(&(x2 as usize, y2 as usize)) {
                continue;
            }
            visited_places.insert((x2 as usize, y2 as usize));
        }
    }
}

fn find_trailheads(matrix: &Matrix<usize>) -> Vec<(usize, usize)> {
    let mut trailheads = Vec::new();

    for (x, row) in matrix.iter().enumerate() {
        for (y, _) in row.iter().enumerate() {
            if matrix[x][y] == 0 {
                trailheads.push((x, y));
            }
        }
    }

    trailheads
}
type Matrix<T> = Vec<Vec<T>>;

fn parse_to_matrix(input: &str) -> Matrix<usize> {
    let lines: Vec<&str> = input.lines().collect();
    let mut matrix: Matrix<char> = Vec::new();
    for line in lines {
        matrix.push(line.chars().collect());
    }
    matrix
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|c| c.to_digit(10).unwrap() as usize)
                .collect()
        })
        .collect()
}
