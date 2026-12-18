use rand::RngExt;
use crate::globalfunctions;

pub fn main() {
    use text_io;

    println!("==== Number Guesser ====");
    println!("Select the highest possible number:");
    println!("1. 10");
    println!("2. 100");
    println!("3. 1000");

    let input: i32 = text_io::read!();
    let highest_number: i32 = match input {
        1 => 10,
        2 => 100,
        _ => 1000
    };

    let number: i32 = rand::rng().random_range(1..highest_number);
    let mut guess: i32 = 0;

    while guess != number {
        println!("Enter a guess");
        guess = text_io::read!();
    }
}