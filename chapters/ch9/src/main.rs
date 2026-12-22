use std::fs::File;
use std::io::{self, ErrorKind, Read};

fn main() {
    panicking();
    err_propagation();
}

#[allow(unused)]
fn panicking() {
    let greeting_file_result = File::open("hello.txt");

    // Nested Result unwrapping
    let greeting_file = match greeting_file_result {
        Ok(file) => file,
        Err(err) => match err.kind() {
            ErrorKind::NotFound => match File::create("hello.txt") {
                Ok(f) => f,
                Err(err) => panic!("Could not create file hello.txt: {err:?}"),
            },
            _ => panic!("Coult not open file hello.txt: {err:?}"),
        },
    };

    // Terser unwrapping with `unwrap_or_else`
    let greeting_file = File::open("hello.txt").unwrap_or_else(|err| {
        if err.kind() == ErrorKind::NotFound {
            File::create("world.txt").unwrap_or_else(|err| {
                panic!("Count not create file hello.txt: {err:?}");
            })
        } else {
            panic!("Count not open file hello.txt: {err:?}");
        }
    });

    // Even terser with `unwrap`
    let greeting_file = File::open("hello.txt").unwrap();

    // Same as unwrap, but with a better error
    let greeting_file = File::open("hello.txt").expect("hello.txt should exist in this project");
}

#[allow(unused)]
fn err_propagation() {
    let username = read_username_from_file();
    println!("username: {username:?}");
}

#[allow(unused)]
fn read_username_from_file() -> Result<String, io::Error> {
    let file_res = File::open("hello.txt");

    // Repeatedly using match
    let mut username_file = match file_res {
        Ok(file) => file,
        Err(e) => return Err(e),
    };

    let mut username = String::new();

    match username_file.read_to_string(&mut username) {
        Ok(_) => Ok(username),
        Err(e) => Err(e),
    };

    // Using `?`
    let mut username = String::new();
    File::open("hello.txt")?.read_to_string(&mut username)?;
    Ok(username)
}
