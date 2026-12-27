use ch10::generics::{self, Point2D};
use ch10::traits;

fn main() {
    let number_list = vec![
        Point2D { x: 34, y: 34 },
        Point2D { x: 50, y: 50 },
        Point2D { x: 25, y: 25 },
        Point2D { x: 100, y: 100 },
        Point2D { x: 65, y: 65 },
    ];

    let largest = generics::maximum(&number_list);

    assert!(*largest == Point2D { x: 100, y: 100 });
    println!("The largest point is {}", traits::fmt_point(largest));
}

