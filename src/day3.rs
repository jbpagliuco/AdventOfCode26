use crate::{
	Solver,
	grid::{
		Grid,
		GridCoord,
	},
};

pub const FILENAME: &str = file!();

// Part 1
pub struct Part1 {
	grid: Grid<bool>,
}

impl Solver for Part1 {
	type Output = u32;

	fn parse(input: String) -> Self {
		let mut grid = Vec::new();

		for line in input.lines() {
			let row = line.chars().map(|c| c == '#').collect();
			grid.push(row);
		}

		Self {
			grid: Grid::new(grid.into_iter().collect()),
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(329)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut num = 0;

		let rows = self.grid.rows();
		let cols = self.grid.cols();

		for coord in self.grid.coord_iter() {
			if !self.grid.get_unchecked(coord) {
				continue;
			}

			let length = (rows - coord.row).min(cols - coord.col);
			for delta in 1..length {
				if *self.grid.get_unchecked(GridCoord::new(coord.row, coord.col + delta))
					&& *self.grid.get_unchecked(GridCoord::new(coord.row + delta, coord.col))
					&& *self.grid.get_unchecked(GridCoord::new(coord.row + delta, coord.col + delta))
				{
					num += 1;
				}
			}
		}

		Some(num)
	}
}



// Part 2
pub struct Part2 {
	grid: Grid<bool>,
}

impl Solver for Part2 {
	type Output = u32;

	fn parse(input: String) -> Self {
		let mut grid = Vec::new();

		for line in input.lines() {
			let row = line.chars().map(|c| c == '#').collect();
			grid.push(row);
		}

		Self {
			grid: Grid::new(grid.into_iter().collect()),
		}
	}

	fn expected_output() -> Option<Self::Output> {
		Some(1622)
	}

	fn solve(&self) -> Option<Self::Output> {
		let mut num = 0;

		let rows = self.grid.rows();
		let cols = self.grid.cols();

		for coord in self.grid.coord_iter() {
			if !self.grid.get_unchecked(coord) {
				continue;
			}

			for row2 in coord.row..rows {
				for col2 in coord.col + 1..cols {
					let coord2 = GridCoord::new(row2, col2);
					if !self.grid.get_unchecked(coord2) {
						continue;
					}

					let Some(coord3) = self.grid.move_coord(coord2, (coord2 - coord).mirror()) else { continue };
					let Some(value3) = self.grid.get(coord3) else { continue };
					if !value3 {
						continue;
					}

					let Some(coord4) = self.grid.move_coord(coord3, (coord3 - coord2).mirror()) else { continue };
					let Some(value4) = self.grid.get(coord4) else { continue };
					if !value4 {
						continue;
					}

					num += 1;
				}
			}
		}

		Some(num)
	}
}
