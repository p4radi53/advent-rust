use std::collections::HashMap;

use super::DaySolver;

pub struct Day08Solver;

impl DaySolver for Day08Solver {
    fn day_number(&self) -> i32 {
        8
    }

    fn part_one(&self, contents: &str) -> String {
        let matrix = parse_to_matrix(contents);
        let locations = find_locations(matrix);

        for (frequency, coordinates) in locations {
            // let coordinate_pairs: Vec<((usize, usize), ((usize, usize), (usize, usize)))> =
            //     coordinates
            //         .iter()
            //         .enumerate()
            //         .flat_map(|(i, &x)| coordinates[i + 1..].iter().map(move |&y| (x, y)))
            //         .map(|coordinate_pair| {
            //             let vector = calculate_vector(&coordinate_pair);
            //             (coordinate_pair, vector)
            //         })
            // .collect();

            // let _vectors = coordinate_pairs
            //     .clone()
            //     .iter()
            //     .map(|coordinate_pair| calculate_vector(coordinate_pair));

            // let _v = coordinate_pairs
            //     .into_iter()
            //     .zip(_vectors.into_iter())
            //     .map(|x| {
            //         let ((x1, y1), (x2, y2)) = x.0;
            //     });
            // ()
        }

        "hello".to_string()
    }

    fn part_two(&self, contents: &str) -> String {
        "hello".to_string()
    }
}

type Matrix<T> = Vec<Vec<T>>;

fn parse_to_matrix(input: &str) -> Matrix<char> {
    let lines: Vec<&str> = input.lines().collect();
    let mut matrix: Matrix<char> = Vec::new();
    for line in lines {
        matrix.push(line.chars().collect());
    }
    matrix
}

fn find_locations(matrix: Matrix<char>) -> HashMap<char, Vec<(usize, usize)>> {
    let mut locations: HashMap<char, Vec<(usize, usize)>> = HashMap::new();

    for (i, x) in matrix.iter().enumerate() {
        for (j, &y) in x.iter().enumerate() {
            locations.entry(y).or_insert_with(Vec::new).push((i, j));
        }
    }

    locations
}

fn calculate_vector(coordinate_pair: &((usize, usize), (usize, usize))) -> (usize, usize) {
    let ((x1, y1), (x2, y2)) = coordinate_pair;
    (x1 - x2, y1 - y2)
}
