use super::DaySolver;

pub struct Day04Solver;

impl DaySolver for Day04Solver {
    fn day_number(&self) -> i32 {
        4
    }

    fn part_two(&self, contents: &str) -> String {
        let vec: Vec<Vec<char>> = contents
            .lines()
            .map(|line| line.chars().collect())
            .collect();
        let y_len = vec.len();
        let x_len = vec.len();
        let mut counter = 0;

        for y in 0..y_len {
            for x in 0..x_len {
                if vec[y][x] != 'A' {
                    continue;
                }

                if (y == 0) || (x == 0) || (y == y_len - 1) || (x == x_len - 1) {
                    continue;
                }

                let is_mas = (vec[y + 1][x + 1] == 'M' && vec[y - 1][x - 1] == 'S')
                    || (vec[y + 1][x + 1] == 'S' && vec[y - 1][x - 1] == 'M');

                let is_mas2 = (vec[y + 1][x - 1] == 'M' && vec[y - 1][x + 1] == 'S')
                    || (vec[y + 1][x - 1] == 'S' && vec[y - 1][x + 1] == 'M');

                if is_mas && is_mas2 {
                    counter += 1;
                }
            }
        }

        counter.to_string()
    }

    fn part_one(&self, contents: &str) -> String {
        let vec: Vec<Vec<char>> = contents
            .lines()
            .map(|line| line.chars().collect())
            .collect();

        let possible_moves: Vec<(i32, i32)> = vec![
            (0, 1),
            (1, 1),
            (1, 0),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
            (-1, 1),
        ];
        let y_len = vec.len();
        let x_len = vec.get(0).unwrap().len();
        let mut counter = 0;

        for y in 0..y_len {
            for x in 0..x_len {
                if vec[y][x] != 'X' {
                    // println!("skipped not x");
                    // dbg!(vec[y][x]);
                    // dbg!(y, x);
                    continue;
                };

                for (dy, dx) in &possible_moves {
                    if (y as i32 + 3 * dy) < 0
                        || (x as i32 + 3 * dx) < 0
                        || (y as i32 + 3 * dy) >= y_len as i32
                        || (x as i32 + 3 * dx) >= x_len as i32
                    {
                        // println!("skipped too close");
                        // dbg!(y, x, dy, dx);
                        continue;
                    }
                    if check_string(y, x, dy, dx, &vec) {
                        // dbg!(counter);
                        counter += 1;
                    }
                }
            }
        }

        format!("{}", counter)
    }
}

fn check_string(y: usize, x: usize, dy: &i32, dx: &i32, vec: &Vec<Vec<char>>) -> bool {
    let mut new_vec: Vec<char> = Vec::new();
    new_vec.push(vec[y][x]);
    // dbg!(y, x, dy, dx);
    for i in 1..4 {
        let new_x = x as i32 + dx * i;
        let new_y = y as i32 + dy * i;
        // dbg!(new_x, new_y);

        let new_letter = vec[new_y as usize][new_x as usize];

        new_vec.push(new_letter);
    }

    if String::from_iter(&new_vec) == "XMAS" {
        dbg!(String::from_iter(new_vec), true);
        return true;
    } else {
        dbg!(String::from_iter(new_vec), false);
        return false;
    }
}

#[cfg(test)]
mod tests {
    use super::Day04Solver;
    use super::DaySolver;

    #[test]
    fn test_one() {
        let solver = Day04Solver;
        let score = solver.part_one(
            "MMMSXXMASM\nMSAMXMSMSA\nAMXSXMAAMM\nMSAMASMSMX\nXMASAMXAMM\nXXAMMXXAMA\nSMSMSASXSS\nSAXAMASAAA\nMAMMMXMMMM\nMXMXAXMASX",
        );
        let score_int: i32 = score.parse().unwrap();
        assert_eq!(score_int, 18);
    }
}
