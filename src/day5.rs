use std::collections::HashSet;

use crate::Solver;

pub const FILENAME: &str = file!();



#[derive(Clone, Copy)]
enum Button {
	Append(u64),
	Multiply(u64),
	Divide(u64),
	Replace(u64, u64),
	ToOctal,
	Backspace,
}

impl Button {
	pub fn parse(input: &str) -> Self {
		let length = input.len();
		let contents = &input[1..length - 1];

		if contents.starts_with('*') {
			let value = contents[1..length - 2].parse().unwrap();
			return Button::Multiply(value);
		}

		if contents.starts_with('/') {
			let value = contents[1..length - 2].parse().unwrap();
			return Button::Divide(value);
		}

		if contents == "oct" {
			return Button::ToOctal;
		}

		if contents == "bksp" {
			return Button::Backspace;
		}

		if contents.len() == 1 {
			let value = contents.parse().unwrap();
			return Button::Append(value);
		}

		let source = contents[0..1].parse().unwrap();
		let target = contents[3..4].parse().unwrap();
		return Button::Replace(source, target);
	}

	pub fn apply(&self, value: u64) -> u64 {
		match self {
			Button::Append(num) => value * 10 + num,
			Button::Multiply(num) => value * num,
			Button::Divide(num) => value / num,
			Button::Replace(source, target) => {
				if value == 0 {
					return *target;
				}

				let mut input = value;
				let mut output = 0;

				let mut place = 1;
				while input > 0 {
					let digit = input % 10;

					if digit == *source {
						output += target * place;
					} else {
						output += digit * place
					}

					input /= 10;
					place *= 10;
				}

				output
			}
			Button::ToOctal => format!("{value:o}").parse().unwrap(),
			Button::Backspace => value / 10,
		}
	}
}

impl std::fmt::Display for Button {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Button::Append(value) => write!(f, "[{value}]"),
			Button::Multiply(value) => write!(f, "[*{value}]"),
			Button::Divide(value) => write!(f, "[/{value}]"),
			Button::Replace(source, target) => write!(f, "[{source}->{target}]"),
			Button::ToOctal => write!(f, "[oct]"),
			Button::Backspace => write!(f, "[bksp]"),
		}
	}
}



// Part 1
pub struct Part1 {
	buttons: Box<[Button]>,
}

impl Solver for Part1 {
	type Output = u64;

	fn parse(input: String) -> Self {
		let buttons = input.split_whitespace().map(Button::parse).collect();
		Self {
			buttons,
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(26341)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut found = HashSet::new();
		self.apply_buttons(0, &mut found, 1);

		let sum = found.iter().sum();
		Some(sum)
	}
}

impl Part1 {
	fn apply_buttons(&self, value: u64, found: &mut HashSet<u64>, depth: u32) {
		if depth > 3 {
			return;
		}

		for button in &self.buttons {
			let next = button.apply(value);
			if next == value {
				continue;
			}

			found.insert(next);
			self.apply_buttons(next, found, depth + 1);
		}
	}
}



// Part 2
pub struct Part2 {
	buttons: Box<[Button]>,
}

impl Solver for Part2 {
	type Output = u64;

	fn parse(input: String) -> Self {
		let buttons = input.split_whitespace().map(Button::parse).collect();
		Self {
			buttons,
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(40190719)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut found = HashSet::new();
		self.apply_buttons(0, &mut found);

		let sum = found.iter().sum();
		Some(sum)
	}
}

impl Part2 {
	fn apply_buttons(&self, value: u64, found: &mut HashSet<u64>) {
		for button in &self.buttons {
			let next = button.apply(value);
			if next == value {
				continue;
			}

			if found.contains(&next) || next >= 10000 {
				continue;
			}

			found.insert(next);
			self.apply_buttons(next, found);
		}
	}
}
