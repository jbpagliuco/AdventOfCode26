use std::collections::HashMap;

use crate::Solver;

pub const FILENAME: &str = file!();

// Part 1
pub struct Part1 {
	ids: Box<[u64]>
}

impl Solver for Part1 {
	type Output = u64;

	fn parse(input: String) -> Self {
		Self {
			ids: input.lines().map(|line| line.parse().unwrap()).collect()
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(114404778)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut counts = HashMap::<u64, u32>::new();
		for id in &self.ids {
			counts.entry(*id).and_modify(|c| *c += 1).or_insert(1);
		}

		let mut counts = counts.into_iter().collect::<Vec<_>>();
		counts.sort_by(|a, b| b.1.cmp(&a.1));

		let result = counts[0..3].iter().map(|x| x.0).product();
		Some(result)
	}
}



// Part 2
pub struct Part2 {
	ids: Box<[u64]>
}

impl Solver for Part2 {
	type Output = u64;

	fn parse(input: String) -> Self {
		Self {
			ids: input.lines().map(|line| line.parse().unwrap()).collect()
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(301848182)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut counts = HashMap::<u64, u32>::new();
		for id in &self.ids {
			counts.entry(*id).and_modify(|c| *c += 1).or_insert(1);
		}

		let mut counts = counts.into_iter().collect::<Vec<_>>();
		counts.sort_by(|a, b| a.1.cmp(&b.1));

		let result = counts[0..3].iter().map(|x| x.0).product();
		Some(result)
	}
}
