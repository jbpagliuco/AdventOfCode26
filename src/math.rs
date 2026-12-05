use std::ops::Neg;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2<T> {
	pub x: T,
	pub y: T
}

impl<T> Vec2<T> {
	pub fn new(x: T, y: T) -> Self {
		Self {
			x,
			y
		}
	}

	pub fn mirror(self) -> Self where T: Neg<Output = T> {
		Self {
			x: -self.y,
			y: self.x
		}
	}
}