// For converting vector to string
fn to_string(vec:Vec<char>) -> String{
    return vec.iter().collect::<String>();
}

// Driver code

fn main() {
    let str1 = vec!['H', 'e', 'l', 'l', 'o'];
    println!("{}", to_string(str1));
}
