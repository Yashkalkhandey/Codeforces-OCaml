#![allow(unused)]
use std::io::stdin;

fn take_int() -> i64 {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    return input.trim().parse().unwrap();
}

fn take_vector() -> Vec<i64> {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    let arr: Vec<i64> = input
        .trim()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    return arr;
}

fn take_string() -> Vec<char> {
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    let vec: Vec<char> = input.trim().chars().collect();
    return vec;
}
fn to_string(vec: Vec<char>) -> String {
    return vec.iter().collect::<String>();
}

fn solve() {
    let n_c = take_vector();
    let n = n_c[0];
    let c = n_c[1];
    let mut a = take_vector();
    let mut b = take_vector();
    let mut cases = 0;
    let mut case1 = 0;
    let mut case2 = 0;
    for i in 0..a.len()  {
        let mut temp = a[i] - b[i];
        if (temp != temp.abs()) {
            cases = 2;
            break;
        } else {
            case1 += temp;
            cases = 1;
        }
    }
    b.sort();
    a.sort();
    let mut ans = false;
    for i in 0..a.len() {
        let mut temp = a[i] - b[i];
        case2 += temp;
        if (temp != temp.abs()) {
            ans = true;
            break;
        }
    }
    let noans = -1;
    if (ans == true) {
        println!("{}", noans);
    } else {
        if (cases == 1) {
            println!("{}", case1);
        } else {
            println!("{}", case2 + c);
        }
    }
}

pub fn main() {
    let t = take_int();
    for _ in 0..t {
        solve();
    }
}
