use std::ops::Add;
use std::fmt::Display;

use crate::generics::Point2D;

pub trait Point<T> {
    fn x(&self) -> &T;

    fn y(&self) -> &T {
        self.x()
    }
}

impl<T> Point<T> for Point2D<T> {
    fn x(&self) -> &T {
        &self.x
    }
    fn y(&self) -> &T {
        &self.y
    }
}

#[derive(Debug)]
pub struct Point3D<T> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T> Point<T> for Point3D<T> {
    fn x(&self) -> &T {
        &self.x
    }
    fn y(&self) -> &T {
        &self.y
    }
}

#[derive(Debug)]
pub struct Point1D<T> {
    pub x: T,
}

impl<T> Point<T> for Point1D<T> {
    fn x(&self) -> &T {
        &self.x
    }
}

// Trait parameter syntax
pub fn fmt_point<T: Display>(point: &impl Point<T>) -> String {
    format!("({}, {})", point.x(), point.y())
}

// Trait bound syntax
pub fn print_point<T: Display, P: Point<T>>(point: &P) {
    println!("{}", fmt_point(point));
}

// Multiple trait bounds with `+`
pub fn add_points<T: Add<Output = T> + Copy>(p1: &impl Point<T>, p2: &impl Point<T>) -> impl Point<T> {
    Point2D {
        x: *p1.x() + *p2.x(),
        y: *p1.y() + *p2.y(),
    }
}

// Clear trait bounds with `where` clauses
pub fn print_sum_points<T, U>(p1: &U, p2: &U)
where
    T: Display + Add<Output = T> + Copy,
    U: Point<T>,
{
    println!(
        "{} + {} = {}",
        fmt_point(p1),
        fmt_point(p2),
        fmt_point(&add_points(p1, p2))
    );
}
