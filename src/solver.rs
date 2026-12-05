use std::{
	fmt::Debug,
	time::Instant,
};



pub trait Solver {
	type Output: Debug + PartialEq;

	fn parse(input: String) -> Self;
	fn expected_output() -> Option<Self::Output>;
	fn solve(&self) -> Option<Self::Output>;
}

pub fn run_solver<T: Solver>(filename: &str, part: i32) {
	println!("Running part {part}...");

	// Parse input
	let filename = filename.replace("src\\", "input\\").replace(".rs", ".txt");
	let input = read_input(&filename);

	// Solve
	let timer = Instant::now();
	let solver = T::parse(input);
	let elapsed = timer.elapsed();
	println!("Parse took {elapsed:?}");

	let timer = Instant::now();
	let answer = solver.solve();
	let elapsed = timer.elapsed();
	println!("Solve took {elapsed:?}");

	// Print output
	println!("Expected Answer: {:?}", T::expected_output());
	println!("Actual Answer:   {answer:?}");
	println!("{}", if answer == T::expected_output() { "Correct!" } else { "Wrong!" });
	println!();
}

/// Read input file into a String.
pub fn read_input(filename: &str) -> String {
	let cwd = std::env::current_dir().unwrap();
	let path = cwd.join(filename);
	std::fs::read_to_string(&path).expect(&format!("failed to read input file {path:?}"))
}
