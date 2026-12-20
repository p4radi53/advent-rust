use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn parse_line(line: &str, acc: i64) -> Result<i64, Box<dyn Error>> {
    let parts: Vec<&str> = line.split(' ').collect();
    match parts.as_slice() {
        ["acc", "=", x, "-", "acc"] => {
            let x: i64 = x.parse()?;
            Ok(x - acc)
        }
        ["acc", "=", "acc", "+", x] => {
            let x: i64 = x.parse()?;
            Ok(acc + x)
        }
        ["acc", "=", x, "-", "acc", "if", "acc", ">", y] => {
            if !(acc > y.parse::<i64>()?) {
                Ok(acc)
            } else {
                let x: i64 = x.parse()?;
                Ok(x - acc)
            }
        }
        ["acc", "=", "acc", "+", x, "if", "acc", ">", y] => {
            if !(acc > y.parse::<i64>()?) {
                Ok(acc)
            } else {
                let x: i64 = x.parse()?;
                Ok(acc + x)
            }
        }
        ["acc", "=", x, "-", "acc", "if", "acc", "<", y] => {
            if !(acc < y.parse::<i64>()?) {
                Ok(acc)
            } else {
                let x: i64 = x.parse()?;
                Ok(x - acc)
            }
        }
        ["acc", "=", "acc", "+", x, "if", "acc", "<", y] => {
            if !(acc < y.parse::<i64>()?) {
                Ok(acc)
            } else {
                let x: i64 = x.parse()?;
                Ok(acc + x)
            }
        }
        _ => Err(format!("unkonwn line {line}").into()),
    }
}

struct Range {
    lower_bound: i64,
    upper_bound: i64,
}

enum Value {
    Range(Range),
    Number(i64),
}

impl Range {
    fn new() -> Self {
        Self {
            lower_bound: i64::MIN,
            upper_bound: i64::MAX,
        }
    }
}

fn parse_line2(line: &str, acc: i64) -> Result<i64, Box<dyn Error>> {
    let values: Vec<Value> = vec![Value::Number(2026)];

    let unknown = || format!("unknown line {line}");
    let (assignment, condition) = match line.split_once(" if ") {
        Some((a, c)) => (a, Some(c)),
        None => (line, None),
    };

    let parts: Vec<&str> = assignment.split(' ').collect();
    let (x, apply): (&str, fn(i64, i64) -> i64) = match parts.as_slice() {
        ["acc", "=", x, "-", "acc"] => (x, |acc, x| x - acc),
        ["acc", "=", "acc", "+", x] => (x, |acc, x| acc - x),
        _ => return Err(unknown().into()),
    };

    if let Some(condition) = condition {
        let tokens: Vec<&str> = condition.split(' ').collect();
        let holds = match tokens.as_slice() {
            ["acc", ">", y] => acc > y.parse()?,
            ["acc", "<", y] => acc < y.parse()?,
            _ => return Err(unknown().into()),
        };
        if !holds {
            return Ok(acc);
        }
    }
    Ok(apply(acc, x.parse()?))
}
fn main() {
    let input = BufReader::new(File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/input/11.txt")).expect("couldn't open file"));

    let mut acc = 2026;
    for line in input.lines() {
        let line = line.unwrap();
        acc = parse_line(&line, acc).unwrap_or_else(|e| {
            eprintln!("{e}");
            acc // keep the old value
        });
    }
    println!("Result {}", acc);
}
