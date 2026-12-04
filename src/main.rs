mod solver;
pub use solver::*;

 // UPDATE ME EACH DAY!
mod day2;
use day2 as today;

fn main() {
	run_solver::<today::Part1>(today::FILENAME, 1);
	run_solver::<today::Part2>(today::FILENAME, 2);
}
