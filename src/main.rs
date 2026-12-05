mod solver;
pub use solver::*;

mod grid;
mod math;

// UPDATE ME EACH DAY!
mod day4;
use day4 as today;

fn main() {
	run_solver::<today::Part1>(today::FILENAME, 1);
	run_solver::<today::Part2>(today::FILENAME, 2);
}
