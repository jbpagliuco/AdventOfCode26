mod solver;
pub use solver::*;

mod day1;

use day1 as today; // UPDATE ME EACH DAY!

fn main() {
	run_solver::<today::Part1>(today::FILENAME, 1);
	run_solver::<today::Part2>(today::FILENAME, 2);
}
