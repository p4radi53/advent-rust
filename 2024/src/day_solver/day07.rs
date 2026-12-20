use super::DaySolver;

pub struct Day07Solver;

impl DaySolver for Day07Solver {
    fn part_one(&self, contents: &str) -> String {
        let equations = parse_contents(contents);

        let elements = vec!['+', '*'];
        let mut counter = 0;

        for equation in equations {
            let num_elements = equation.elements.len() - 1;
            let permutations = generate_permutations(&elements, num_elements);
            let mut is_proper = false;

            for permutation in permutations {
                let mut result = equation.elements[0];
                for (i, op) in permutation.chars().enumerate() {
                    match op {
                        '+' => result += equation.elements[i + 1],
                        '*' => result *= equation.elements[i + 1],
                        _ => panic!("Invalid operation: {}", op),
                    }
                }

                if result == equation.result {
                    is_proper = true;
                    break;
                }
            }

            if is_proper {
                let element_sum: i64 = equation.result;
                counter += element_sum;
            }
        }

        counter.to_string()
    }
    fn part_two(&self, contents: &str) -> String {
        let equations = parse_contents(contents);

        let elements = vec!['+', '*', '|'];
        let mut counter = 0;

        for equation in equations {
            let num_elements = equation.elements.len() - 1;
            let permutations = generate_permutations(&elements, num_elements);
            let mut is_proper = false;

            for permutation in permutations {
                let mut result = equation.elements[0];
                for (i, op) in permutation.chars().enumerate() {
                    match op {
                        '+' => result += equation.elements[i + 1],
                        '*' => result *= equation.elements[i + 1],
                        '|' => {
                            result = format!("{}{}", result, equation.elements[i + 1])
                                .parse::<i64>()
                                .unwrap()
                        }
                        _ => panic!("Invalid operation: {}", op),
                    }
                }

                if result == equation.result {
                    is_proper = true;
                    break;
                }
            }

            if is_proper {
                let element_sum: i64 = equation.result;
                counter += element_sum;
            }
        }

        counter.to_string()
    }
    fn day_number(&self) -> i32 {
        7
    }
}

fn parse_contents(contents: &str) -> Vec<Equation> {
    let equations = contents
        .lines()
        .map(|x| {
            let split = x.split_once(":").unwrap();
            let (equation_result, equation_elements) = split;
            let equation_result_parsed = equation_result.trim().parse::<i64>().unwrap();

            let equation_elements_parsed: Vec<i64> = equation_elements
                .trim()
                .split(" ")
                .map(|x| x.parse::<i64>().unwrap())
                .collect();

            Equation {
                result: equation_result_parsed,
                elements: equation_elements_parsed,
            }
        })
        .collect();

    equations
}

#[derive(Debug)]
struct Equation {
    result: i64,
    elements: Vec<i64>,
}

fn generate_permutations(elements: &[char], length: usize) -> Vec<String> {
    let mut results = Vec::new();
    let mut current = vec![' '; length];
    backtrack(elements, &mut current, 0, &mut results);
    results
}

fn backtrack(elements: &[char], current: &mut Vec<char>, depth: usize, results: &mut Vec<String>) {
    if depth == current.len() {
        results.push(current.iter().collect());
        return;
    }

    for &element in elements {
        current[depth] = element;
        backtrack(elements, current, depth + 1, results);
    }
}

#[cfg(test)]
mod tests {
    use crate::day_solver::DaySolver;

    use super::Day07Solver;

    #[test]
    fn test_oner() {
        let input = r#"190: 10 19
        3267: 81 40 27
        83: 17 5
        156: 15 6
        7290: 6 8 6 15
        161011: 16 10 13
        192: 17 8 14
        21037: 9 7 18 13
        292: 11 6 16 20"#;

        let expected_result = "3749";

        let solver = Day07Solver;
        let actual_result = solver.part_one(&input);
        assert_eq!(expected_result, actual_result);
    }
}
