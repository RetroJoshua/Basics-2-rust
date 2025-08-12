use std::io;
fn main() {
    println!("Hello, world!");
    let mut hi = String::new();
    io::stdin().read_line(&mut hi).expect("No input given");
    println!("The input value {}",hi);
}
