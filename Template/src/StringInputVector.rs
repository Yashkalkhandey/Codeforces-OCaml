use std::io;

fn take_string() -> Vec<char> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let vec: Vec<char> = input.trim().chars().collect();
    return vec;
}

pub fn main() {
    let string1 = take_string();
    println!("{:?}", string1);
    println!("First and last char of string1 are : {} {}", string1[0], string1[string1.len()-1]);
}
