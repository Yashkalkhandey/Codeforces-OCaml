#![allow(unused)]

use std::io::stdin;

fn take_int() -> usize {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    return input.trim().parse().unwrap()
}

fn take_vector() -> Vec<usize> {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    let arr: Vec<usize> = input.trim().split_whitespace().map(|x| x.parse().unwrap()).collect();
    return arr;
}

fn take_string() -> Vec<char> {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    let vec:Vec<char> = input.trim().chars().collect();
    return vec;
}
fn to_string(vec:Vec<char>) -> String{return vec.iter().collect::<String>();}


fn solve() {
    let n = take_int();
    let mut treee = vec![Vec::<usize>::new(); n+1];
    let p_input = take_vector();
    for i in 2..=n{
        let p = p_input[i-2];
        treee[p].push(i);
        treee[i].push(p);
    }
    for i in 1..=n{
        print!("{} : " , i );
        for &u in &treee[i]{
          print!("{} ", u);
        }
        println!();
    }
}


pub fn main() {
    let t = take_int();
    for _ in 0..t { solve(); }
}
