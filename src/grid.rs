use std::ops::Sub;

use crate::math::Vec2;

pub struct Grid<T> {
	cells: Box<[Box<[T]>]>,
	cols: usize,
}

impl<T> Grid<T> {
	pub fn new(cells: Box<[Box<[T]>]>) -> Self {
		let cols = cells.get(0).map_or_default(|r| r.len());

		Self {
			cells,
			cols,
		}
	}

	pub fn rows(&self) -> usize {
		self.cells.len()
	}

	pub fn cols(&self) -> usize {
		self.cols
	}

	pub fn coord_iter(&self) -> GridCoordIter<'_, T> {
		GridCoordIter::new(self, GridCoord::new(0, 0), GridCoord::new(self.rows(), self.cols))
	}

	pub fn get(&self, coord: GridCoord) -> Option<&T> {
		self.cells.get(coord.col).and_then(|row| row.get(coord.row))
	}

	pub fn get_unchecked(&self, coord: GridCoord) -> &T {
		self.get(coord).unwrap()
	}

	pub fn move_coord(&self, coord: GridCoord, delta: Vec2<i32>) -> Option<GridCoord> {
		let row = coord.row as i32 + delta.y;
		let col = coord.col as i32 + delta.x;

		if row >= 0 && row < self.rows() as i32 && col >= 0 && col < self.cols as i32 {
			return Some(GridCoord::new(row as usize, col as usize));
		}

		return None;
	}

	pub fn wrap_coord(&self, coord: GridCoord, delta: usize) -> Option<GridCoord> {
		let col = coord.col + delta;
		if col >= self.cols() {
			let row = coord.row + 1;
			if row >= self.rows() {
				return None;
			}

			return Some(GridCoord::new(row, 0));
		} else {
			return Some(GridCoord::new(coord.row, col));
		}
	}

	pub fn print<F: FnMut(&T) -> String>(&self, mut f: F) {
		for row in &self.cells {
			for value in row {
				print!("{}", (f)(value));
			}
			println!("");
		}
	}
}



#[derive(Clone, Copy, PartialEq)]
pub struct GridCoord {
	pub row: usize,
	pub col: usize,
}

impl GridCoord {
	pub fn new(row: usize, col: usize) -> Self {
		Self {
			row,
			col,
		}
	}
}

impl Sub for GridCoord {
	type Output = Vec2<i32>;

	fn sub(self, rhs: Self) -> Self::Output {
		Vec2::new(rhs.col as i32 - self.col as i32, rhs.row as i32 - self.row as i32)
	}
}



pub struct GridCoordIter<'g, T> {
	grid: &'g Grid<T>,
	min: GridCoord,
	max: GridCoord,
	cur: Option<GridCoord>,
}

impl<'g, T> GridCoordIter<'g, T> {
	pub fn new(grid: &'g Grid<T>, min: GridCoord, max: GridCoord) -> Self {
		Self {
			grid,
			min,
			max,
			cur: None,
		}
	}
}

impl<'g, T> Iterator for GridCoordIter<'g, T> {
	type Item = GridCoord;

	fn next(&mut self) -> Option<Self::Item> {
		let next = match self.cur {
			Some(cur) => self.grid.wrap_coord(cur, 1)?,
			None => self.min,
		};

		self.cur = Some(next);
		return self.cur;
	}
}
