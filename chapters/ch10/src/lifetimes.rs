use std::fmt::Display;

#[allow(unused)]
fn print_max() {
    let n1 = 1;
    let n2 = 10;

    let s: &'static str = "I have a static lifetime!";

    println!("max: {}", max(&n1, &n2));
}

fn max<'a, T: PartialOrd>(n1: &'a T, n2: &'a T) -> &'a T {
    if n1 >= n2 { n1 } else { n1 }
}

#[allow(unused)]
fn print_max_herald<'a, T, O> (
    x: &'a O,
    y: &'a O,
    herald: T,
) -> &'a O
where
    T: Display,
    O: PartialOrd
{
    println!("Herald: {herald}");

    max(x, y)
}
