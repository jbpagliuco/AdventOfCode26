use crate::Solver;

pub const FILENAME: &str = file!();



#[derive(Clone, Copy, PartialEq)]
enum Waypoint {
	R = 0,
	O,
	Y,
	G,
	B,
	V
}

impl From<char> for Waypoint {
	fn from(value: char) -> Self {
		match value {
			'r' => Waypoint::R,
			'o' => Waypoint::O,
			'y' => Waypoint::Y,
			'g' => Waypoint::G,
			'b' => Waypoint::B,
			'v' => Waypoint::V,
			_ => panic!()
		}
	}
}

impl Waypoint {
	const MAX: u32 = Waypoint::V as u32;

	pub fn distance(&self, other: Waypoint) -> u32 {
		let i1 = *self as u32;
		let i2 = other as u32;

		if i1 < i2 {
			i2 - i1
		} else {
			Self::MAX - i1 + i2 + 1
		}
	}
}



// Part 1
pub struct Part1 {
	waypoints: Box<[Waypoint]>
}

impl Solver for Part1 {
	type Output = u32;

	fn parse(input: String) -> Self {
		let waypoints = input.chars().map(Waypoint::from).collect();

		Self {
			waypoints
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(3270)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut distance = Waypoint::R.distance(self.waypoints[0]);
		for i in 0..self.waypoints.len() - 1 {
			distance += self.waypoints[i].distance(self.waypoints[i + 1]);
		}

		Some(distance)
	}
}



// Part 2
pub struct Part2 {
	waypoints: Box<[Waypoint]>
}

impl Solver for Part2 {
	type Output = u32;

	fn parse(input: String) -> Self {
		let waypoints = input.chars().map(Waypoint::from).collect();

		Self {
			waypoints
		}
	}

	fn expected_output() -> Option<Self::Output> {
		None
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut counts = [0; Waypoint::MAX as usize + 1];
		for waypoint in &self.waypoints {
			counts[*waypoint as usize] += 1;
		}

		let waypoints = [Waypoint::R, Waypoint::V, Waypoint::B, Waypoint::G, Waypoint::Y, Waypoint::O];
		let mut prev: Waypoint = Waypoint::R;
		let mut distance = 0;
		for i in 0..waypoints.len() {
			let count = counts[i];
			if count == 0 {
				continue
			}

			distance += prev.distance(waypoints[i]);
			prev = waypoints[i];

			distance += (count - 1) * (Waypoint::MAX + 1);
		}

		Some(distance)
	}
}
