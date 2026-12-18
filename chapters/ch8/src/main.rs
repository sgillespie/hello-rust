use std::collections::HashMap;

fn main() {
    vectors();
    strings();
    hash_maps();
}

#[allow(unused)]
fn vectors() {
    // Create a vector with the constructor
    let mut v: Vec<i32> = Vec::new();
    v.push(5);
    v.push(6);
    v.push(7);
    v.push(8);

    // Or with a macro
    let mut v = vec![5, 6, 7, 8];

    // Reading elements
    let v3: &i32 = &v[2];
    let v3: Option<&i32> = v.get(2);
    match v3 {
        Some(v) => println!("v[2] = {:?}", v),
        None => panic!("unexpected match!"),
    }

    // This would cause a panic
    // let v100 = &v[99];

    // But this is fine
    let v100 = v.get(99);
    match v100 {
        Some(v) => panic!("{:?}", v),
        None => println!("No value at v[99]"),
    }

    println!("v = {:?}", v);

    v.push(9);
    // This would cause a borrow violation
    // println!("v = {:?}", v3);

    // Iterate over the values
    for i in &v {
        println!("v elem: {i}");
    }

    // Iterate over each value with a mutation
    for i in &mut v {
        *i += 50;
    }
}

#[allow(unused)]
fn strings() {
    // Various ways of creating a string
    let mut s = String::new();
    let s = "initial contents";
    let s = s.to_string();
    let s = String::from("initial contents");

    // Updating strings
    let mut s = String::from("Hello");
    s.push_str(", Rust");
    s.push('!');

    let s1 = String::from("Hello");
    let s2 = String::from(", World!");
    let s3 = s1 + &s2;
    // This would cause an ownership violation
    // println!("{s1}");

    let s1 = String::from("Hello");
    let s = format!("{s1}, Sean!");
}

#[allow(unused)]
fn hash_maps() {
    // Introducing HashhMaps
    let mut scores = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);

    let name = String::from("Green");
    let val = 100;
    scores.insert(name, val);
    // This would create an ownership violation
    // println!("{name}: {val}");

    // Accessing elements
    let team_score = scores.get("Blue").copied().unwrap_or(0);
    // Iterating over entries
    for (key, value) in &scores {
        println!("{key}: {value}");
    }

    // Updating
    scores.insert(String::from("Blue"), 25); // Overwrites the existing value
    scores.entry(String::from("Yellow")).or_insert(50); // Inserts only if doesn't exist

    // Updating based on the old value
    let v = scores.entry(String::from("Blue")).or_insert(0);
    *v += 1;
}
