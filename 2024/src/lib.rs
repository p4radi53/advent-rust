pub mod day_solver;

use day_solver::DaySolver;

pub fn run(day_solver: &dyn DaySolver) {
    let input_file = format!("{}/input/{:02}.txt", env!("CARGO_MANIFEST_DIR"), day_solver.day_number());
    println!("Using input file: {}", input_file);

    let contents = std::fs::read_to_string(&input_file)
        .expect(&format!("Failed to read input file: {}", input_file));

    println!("Result 1: {}", day_solver.part_one(&contents));
    println!("Result 2: {}", day_solver.part_two(&contents));
}
