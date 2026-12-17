use crate::globalfunctions;

pub fn main() {
    println!("Welcome to the Reaction Time Test!");
    println!("You'll wait until the text says *GO* to press enter.");
    println!("False starts are a fail and you'll have to go back to the menu.");
    println!("Press ENTER to continue...");
    globalfunctions::take_empty_input();
}