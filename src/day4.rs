use crate::Solver;

pub const FILENAME: &str = file!();

struct Barcode {
	pub chars: Box<[char]>,
}

impl Barcode {
	pub fn parse(input: &str) -> Self {
		Self {
			chars: input.chars().collect(),
		}
	}

	pub fn test_instruction_count(&self, length: usize) -> bool {
		let mut reservations = vec![None; length].into_boxed_slice();
		for (char_index, &c) in self.chars.iter().enumerate() {
			if c == '?' {
				continue;
			}

			let reservation = &mut reservations[char_index % length];
			match reservation {
				Some(r) => {
					if *r == c {
						continue; // This slot uses the same char; we're good
					} else {
						return false; // This slot uses a different char; the given length doesn't work
					}
				}
				None => *reservation = Some(c), // Reserve this slot
			}
		}

		true
	}

	pub fn find_instruction_count(&self) -> u32 {
		let barcode_length = self.chars.len();

		for length in 1..barcode_length {
			if self.test_instruction_count(length) {
				return length as u32;
			}
		}

		barcode_length as u32
	}
}


// Part 1
pub struct Part1 {
	barcodes: Box<[Barcode]>,
}

impl Solver for Part1 {
	type Output = u32;

	fn parse(input: String) -> Self {
		let barcodes = input.lines().map(Barcode::parse).collect();

		Self {
			barcodes,
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(7993)
	}

	fn solve(&self) -> Option<Self::Output> {
		let output = self.barcodes.iter().map(|b| b.find_instruction_count()).sum();
		Some(output)
	}
}



// Part 2
pub struct Part2 {
	barcode: Barcode,
}

impl Solver for Part2 {
	type Output = u32;

	fn parse(input: String) -> Self {
		let mut chars = Vec::with_capacity(input.len());
		for line in input.lines() {
			chars.extend(line.chars());
		}

		Self {
			barcode: Barcode {
				chars: chars.into_boxed_slice(),
			},
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(1709)
	}

	fn solve(&self) -> Option<Self::Output> {
		Some(self.barcode.find_instruction_count())
	}
}
