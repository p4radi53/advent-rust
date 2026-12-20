use itertools::Itertools;

use super::DaySolver;

pub struct Day09Solver;

#[derive(Debug, Copy, Clone)]
struct File {
    id: Option<usize>,
    disk_space: usize,
}

impl DaySolver for Day09Solver {
    fn part_one(&self, contents: &str) -> String {
        let mut x = contents
            .chars()
            .filter(|&c| c != '\n')
            .enumerate()
            .flat_map(|(i, c)| {
                let size = c.to_digit(10).unwrap() as usize;
                if i % 2 == 0 {
                    vec![i as i32 / 2; size]
                } else {
                    vec![-1; size]
                }
            })
            .collect_vec();

        let mut i = 0;
        let mut j = x.len() - 1;

        while i <= j {
            if x[j] != -1 {
                while x[i] != -1 {
                    i += 1
                }
                x[i] = x[j];
                x[j] = -1;
            }
            j -= 1;
        }

        let result = x
            .iter()
            .filter(|&a| *a != -1)
            .enumerate()
            .map(|(i, &c)| i as i64 * c as i64)
            .sum::<i64>();
        result.to_string()
    }
    fn part_two(&self, contents: &str) -> String {
        let mut file_index = 0;
        let mut disk: Vec<File> = contents
            .chars()
            .filter(|&c| c != '\n')
            .enumerate()
            .map(|(i, x)| {
                let file: File;
                if i % 2 == 0 {
                    file = File {
                        id: Some(file_index),
                        disk_space: x.to_digit(10).unwrap() as usize,
                    };
                    file_index += 1;
                } else {
                    file = File {
                        id: None,
                        disk_space: x.to_digit(10).unwrap() as usize,
                    };
                }
                file
            })
            .collect();

        let mut i = 0;
        let mut j = disk.len() - 1;
        while i <= j {
            if disk[j].id.is_some() {
                while disk[i].id.is_some() || disk[i].disk_space < disk[j].disk_space {
                    i += 1
                }
                if disk[i].disk_space == disk[j].disk_space {
                    disk[i] = disk[j];
                    disk[j].id = None;
                    i = 0;
                }
                if disk[i].disk_space > disk[j].disk_space {
                    disk[i].disk_space -= disk[j].disk_space;
                    disk.insert(i, disk[j]);
                    disk[j + 1].id = None;
                    i = 0;
                }
            }
            j -= 1;
        }
        let result = disk
            .iter()
            .filter(|&a| a.id.is_some())
            .flat_map(|a| vec![a.id; a.disk_space])
            .enumerate()
            .map(|(i, c)| i as i64 * c.unwrap() as i64)
            .sum::<i64>();
        result.to_string()
    }

    fn day_number(&self) -> i32 {
        9
    }
}
