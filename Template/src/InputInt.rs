use std::io;
fn take_int() -> usize {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    return input.trim().parse().unwrap();
}
pub fn main(){
    let n = take_int();
    println!("{}", n);
}
