use std::io;
// mod InputInt;//
fn take_vector() -> Vec<usize> {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    let arr: Vec<usize> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    return arr;
}
pub fn main() {
    let a = take_vector();
    let mut sum = 0;
    for i in 0..a.len() {
        sum += a[i];
    }
    println!("{}", sum);
}
