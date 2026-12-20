#![allow(dead_code)]
#![allow(unused_variables)]

use std::{
    collections::HashMap,
    fs::File,
    io::{BufRead, BufReader},
    ops::{Add, Sub},
    str::FromStr,
};

#[derive(Debug, PartialEq, Clone, Copy)]
struct Coordinates {
    x: i32,
    y: i32,
}

impl Add for Coordinates {
    type Output = Coordinates;

    fn add(self, rhs: Self) -> Self::Output {
        Self::Output {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Sub for Coordinates {
    type Output = Coordinates;

    fn sub(self, rhs: Self) -> Self::Output {
        Coordinates {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

#[derive(Debug)]
enum Definition {
    At(Coordinates),                            // "WV is at 15505,12055"
    From { offset: Coordinates, base: String }, // "MRPK is -2,-308 from SNTB"
    Between(String, String),                    // "HQSW is between FMFQ and GRVVCR"
}

impl FromStr for Coordinates {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (x, y) = s
            .trim()
            .split_once(',')
            .ok_or_else(|| format!("expected 'x,y', got {s:?}"))?;

        Ok(Coordinates {
            x: x.trim().parse().map_err(|e| format!("bad x {x:?}: {e}"))?,
            y: y.trim().parse().map_err(|e| format!("bad y {y:?}: {e}"))?,
        })
    }
}

fn parse_input(input: impl BufRead) -> HashMap<String, Definition> {
    let mut result: HashMap<String, Definition> = HashMap::new();
    let mut reverse_index: HashMap<String, Vec<String>> = HashMap::new();
    for line in input.lines() {
        let line = line.expect("not aline");
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            [a, "is", coordinates, "from", b] => {
                let coordinates: Coordinates = coordinates
                    .parse()
                    .unwrap_or_else(|e| panic!("bad coordinates in {line:?}: {e}"));
                result.insert(
                    a.to_string(),
                    Definition::From {
                        offset: coordinates,
                        base: b.to_string(),
                    },
                );
                reverse_index
                    .entry(b.to_string())
                    .or_default()
                    .push(a.to_string());
            }
            [a, "is", "between", b, "and", c] => {
                result.insert(
                    a.to_string(),
                    Definition::Between(b.to_string(), c.to_string()),
                );
                reverse_index
                    .entry(b.to_string())
                    .or_default()
                    .push(a.to_string());
                reverse_index
                    .entry(c.to_string())
                    .or_default()
                    .push(a.to_string());
            }
            [a, "is", "at", coordinates] => {
                let a = a.to_string();
                let coordinates: Coordinates = coordinates
                    .parse()
                    .unwrap_or_else(|e| panic!("bad coordinates in {line:?}: {e}"));
                result.insert(a, Definition::At(coordinates));
            }
            _ => panic!("didn't parse a line correctly"),
        }
    }
    result
}

fn recurse(point: &str, definitions: &HashMap<String, Definition>) -> Coordinates {
    match definitions
        .get(point)
        .unwrap_or_else(|| panic!("no definition for point {point}"))
    {
        Definition::At(coordinates) => *coordinates,
        Definition::From { offset, base } => {
            let base_position = recurse(base, definitions);
            base_position + *offset
        }
        Definition::Between(a, b) => {
            let a = recurse(a, definitions);
            let b = recurse(b, definitions);

            Coordinates {
                x: (a.x + b.x) / 2,
                y: (a.y + b.y) / 2,
            }
        }
    }
}
fn main() {
    let input = BufReader::new(File::open(concat!(env!("CARGO_MANIFEST_DIR"), "/input/7.txt")).expect("couldn't open file"));
    let definitions = parse_input(input);
    let pos = recurse("SHOVEL", &definitions);
    // let pos = recurse("X", &definitions, &reverse_index);
    dbg!(pos);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_coordinates() {
        let a = Coordinates { x: 1, y: 2 };
        let b = Coordinates { x: 10, y: -5 };
        assert_eq!(a + b, Coordinates { x: 11, y: -3 });
    }
}
