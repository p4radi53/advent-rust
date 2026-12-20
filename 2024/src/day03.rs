use regex::Regex;
use std::fs;

pub fn calculate_day() {
    let contents = fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/input/03.txt")).unwrap();
    println!("Result 1: {}", part_one(&contents));
    println!("Result 2: {}", part_two(&contents));
}

fn part_one(contents: &String) -> i32 {
    let re = reg1();

    let matches: Vec<&str> = re.find_iter(&contents).map(|mat| mat.as_str()).collect();

    let mut score: i32 = 0;
    for match_ in matches {
        let (num1, num2) = get_mul(match_);
        score += num1 * num2;
    }
    score
}

fn reg1() -> Regex {
    Regex::new(r"mul\(\d{1,3},\d{1,3}\)").unwrap()
}

fn part_two(contents: &String) -> i32 {
    let re = reg2();

    let matches: Vec<&str> = re.find_iter(&contents).map(|mat| mat.as_str()).collect();

    let mut score: i32 = 0;
    let mut is_working = true;
    for match_ in matches {
        match match_ {
            "don't()" => is_working = false,
            "do()" => is_working = true,
            _ if match_.starts_with("mul") => {
                if is_working {
                    let (num1, num2) = get_mul(match_);
                    score += num1 * num2;
                }
            }
            _ => println!("unmatched"),
        }
    }
    score
}

fn reg2() -> Regex {
    Regex::new(r"mul\(\d{1,3},\d{1,3}\)|do\(\)|don't\(\)").unwrap()
}

fn get_mul(match_: &str) -> (i32, i32) {
    let inner_part = match_[4..match_.len() - 1].to_string();
    let parts: Vec<&str> = inner_part.split(",").collect();

    let num1: i32 = parts[0].parse().unwrap();
    let num2: i32 = parts[1].parse().unwrap();

    (num1, num2)
}

#[cfg(test)]
mod tests {
    use crate::day03::reg;

    #[test]
    fn test_one() {
        let re = reg();
        let x = re.find("don't()");
        assert_eq!(x.unwrap().as_str(), "don't()")
    }
}
