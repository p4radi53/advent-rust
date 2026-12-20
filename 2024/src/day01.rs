use std::collections::HashMap;
use std::io::BufRead;
use std::{fs::File, io::BufReader};

pub fn calculate_day() {
    let file = File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/input/01.txt")).unwrap();
    let reader = BufReader::new(file);

    let mut first_vec = Vec::new();
    let mut second_vec = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let parts: Vec<&str> = line.split_whitespace().collect();

        let first = parts.get(0).unwrap().parse::<i32>().ok().unwrap();
        let second = parts.get(1).unwrap().parse::<i32>().ok().unwrap();

        first_vec.push(first);
        second_vec.push(second);
    }
    let result1 = first_part(&mut first_vec, &mut second_vec);
    let result2 = second_part(&mut first_vec, &mut second_vec);

    println!("Result 1: {}", result1);
    println!("Result 2: {}", result2);
}

fn first_part(first_vec: &mut Vec<i32>, second_vec: &mut Vec<i32>) -> i32 {
    first_vec.sort_unstable();
    second_vec.sort_unstable();
    let result: i32 = first_vec
        .iter()
        .zip(second_vec.iter())
        .map(|(&a, &b)| (a - b).abs())
        .sum();
    result
}

fn second_part(first_vec: &mut Vec<i32>, second_vec: &mut Vec<i32>) -> i32 {
    let mut scores = HashMap::new();

    for &number in second_vec.iter() {
        *scores.entry(number).or_insert(0) += 1;
    }

    let mut result = 0;
    for &number in first_vec.iter() {
        if let Some(&score) = scores.get(&number) {
            result += score * number;
        }
    }
    result
}
