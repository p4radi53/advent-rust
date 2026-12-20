pub mod day04;
pub mod day05;
pub mod day06;
pub mod day07;
pub mod day08;
pub mod day09;
pub mod day10;

pub trait DaySolver {
    fn day_number(&self) -> i32;
    fn part_one(&self, contents: &str) -> String;
    fn part_two(&self, contents: &str) -> String;
}
