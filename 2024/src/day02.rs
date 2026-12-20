use std::io::BufRead;
use std::{fs::File, io::BufReader};

pub fn calculate_day() {
    let file = File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/input/02.txt")).unwrap();
    let reader = BufReader::new(file);

    let mut reports: Vec<Vec<i32>> = Vec::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let levels: Vec<i32> = line
            .split_whitespace()
            .map(|x| x.parse::<i32>().unwrap())
            .collect();

        reports.push(levels);
    }
    println!("Result 1: {}", part_one(&reports));
    println!("Result 2: {}", part_two(&reports));
}

fn part_one(reports: &Vec<Vec<i32>>) -> i32 {
    let mut is_proper: bool;
    let mut is_ascending: Option<bool>;

    let mut proper_count = 0;
    for report in reports {
        is_proper = true;
        is_ascending = None;
        for window in report.windows(2) {
            if let [previous, current] = window {
                check_if_proper_order(&mut is_ascending, &mut is_proper, previous, current);
                let diff = (current - previous).abs();
                if (diff > 3) || (diff < 1) {
                    is_proper = false;
                }
            }
        }
        if is_proper {
            proper_count += 1;
        }
    }
    proper_count
}

fn part_two(reports: &Vec<Vec<i32>>) -> i32 {
    let mut proper_count = 0;
    for report in reports {
        if check_report(report) {
            proper_count += 1
        };
    }
    proper_count
}

fn check_report(report: &Vec<i32>) -> bool {
    let mut is_proper: bool;
    let mut is_ascending: Option<bool>;
    is_proper = true;
    is_ascending = None;
    for window in report.windows(2) {
        if let [previous, current] = window {
            check_if_proper_order(&mut is_ascending, &mut is_proper, previous, current);
            let diff = (current - previous).abs();
            if (diff > 3) || (diff < 1) {
                is_proper = false;
            }
        }
    }
    is_proper
}

fn check_if_proper_order(
    is_ascending: &mut Option<bool>,
    is_proper: &mut bool,
    previous: &i32,
    current: &i32,
) {
    match is_ascending {
        Some(true) => {
            if current <= previous {
                *is_proper = false;
            }
        }
        Some(false) => {
            if previous <= current {
                *is_proper = false;
            }
        }
        None => {
            if current > previous {
                *is_ascending = Some(true);
            } else {
                *is_ascending = Some(false);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::day02::check_if_proper_order;

    #[test]
    fn test_one() {
        let mut is_ascending = Some(true);
        let mut is_proper = true;
        let previous = 1;
        let current = 1;
        check_if_proper_order(&mut is_ascending, &mut is_proper, &previous, &current);
        assert_eq!(is_proper, false)
    }

    #[test]
    fn test_two() {
        let mut is_ascending = Some(false);
        let mut is_proper = true;
        let previous = 2;
        let current = 1;
        check_if_proper_order(&mut is_ascending, &mut is_proper, &previous, &current);
        assert_eq!(is_proper, true)
    }

    #[test]
    fn test_three() {
        let mut is_ascending = Some(true);
        let mut is_proper = true;
        let previous = 1;
        let current = 2;
        check_if_proper_order(&mut is_ascending, &mut is_proper, &previous, &current);
        assert_eq!(is_proper, true)
    }
}
