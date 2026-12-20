use super::DaySolver;

pub struct Day06Solver;

fn update_field(field: &mut Vec<Vec<char>>, position: (usize, usize)) {
    let (y, x) = position;
    field[y][x] = 'X';
    // dbg!(position);
}

impl DaySolver for Day06Solver {
    fn day_number(&self) -> i32 {
        6
    }

    fn part_one(&self, contents: &str) -> String {
        let mut field = parse_contents(contents);
        let player_location = find_player(&field);
        let mut player = Player {
            position: player_location.unwrap(),
            direction: (-1, 0),
            out_of_bounds: false,
        };
        update_field(&mut field, player.position);
        for _ in 0..100000 {
            player.walk(&mut field);
            update_field(&mut field, player.position);
            if player.out_of_bounds {
                break;
            }
        }

        let result: usize = field
            .iter()
            .map(|x| x.iter().filter(|pole| **pole == 'X').count())
            .sum();
        result.to_string()
    }

    fn part_two(&self, contents: &str) -> String {
        let mut field = parse_contents(contents);
        let player_location = find_player(&field);
        let mut player = Player {
            position: player_location.unwrap(),
            direction: (-1, 0),
            out_of_bounds: false,
        };
        update_field(&mut field, player.position);
        for _ in 0..100000 {
            player.walk(&mut field);
            update_field(&mut field, player.position);
            if player.out_of_bounds {
                break;
            }
        }

        let result: usize = field
            .iter()
            .map(|x| {
                x.iter()
                    .filter(|pole| **pole == 'X' || **pole == '%')
                    .count()
            })
            .sum();

        let touched: usize = field
            .iter()
            .map(|x| x.iter().filter(|pole| **pole == '%').count())
            .sum();

        println!("touched {}", touched);
        result.to_string()
    }
}

fn parse_contents(contents: &str) -> Vec<Vec<char>> {
    let x: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    x
}

fn find_player(field: &Vec<Vec<char>>) -> Option<(usize, usize)> {
    for (i, row) in field.iter().enumerate() {
        if let Some(j) = row.iter().position(|&c| c == '^') {
            return Some((i, j));
        }
    }
    None
}

#[derive(Debug)]
struct Player {
    position: (usize, usize),
    direction: (i32, i32),
    out_of_bounds: bool,
}

impl Player {
    fn walk(&mut self, field: &mut Vec<Vec<char>>) {
        let (y, x) = self.position;
        let (dy, dx) = self.direction;

        let new_y = y as isize + dy as isize;
        let new_x = x as isize + dx as isize;

        let is_move_in_bounds = new_y >= 0
            && new_y < field.len() as isize
            && new_x >= 0
            && new_x < field[0].len() as isize;
        if !is_move_in_bounds {
            println!("out of bounds");
            self.out_of_bounds = true;
            return;
        }

        let new_position = field[new_y as usize][new_x as usize];
        let is_move_not_blocked = new_position != '#' && new_position != '%';
        if is_move_not_blocked {
            self.position = (new_y as usize, new_x as usize);
        } else {
            self.rotate_right();
            field[new_y as usize][new_x as usize] = '%';
            println!("Move blocked, rotating!");
        }
    }

    fn rotate_right(&mut self) {
        let (y, x) = self.direction;
        self.direction = (x, -y);
    }
}
