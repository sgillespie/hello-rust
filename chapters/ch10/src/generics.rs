use core::cmp::Ordering::Equal;
use std::cmp::Ordering;

#[derive(Debug)]
pub struct Point2D<T> {
    pub x: T,
    pub y: T,
}

impl<T: PartialOrd> PartialEq for Point2D<T> {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl<T: PartialOrd> PartialOrd for Point2D<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match self.x.partial_cmp(&other.x) {
            Some(Equal) => self.y.partial_cmp(&other.y),
            ord => ord,
        }
    }
}

pub fn maximum<T: PartialOrd>(numbers: &[T]) -> &T {
    let mut largest = &numbers[0];

    for number in numbers {
        if number > largest {
            largest = number;
        }
    }

    largest
}
