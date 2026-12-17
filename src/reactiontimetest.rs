use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use rand::RngExt;
use crate::globalfunctions;

pub fn main() {
    println!("Welcome to the Reaction Time Test!");
    println!("You'll wait until the text says *GO* to press enter.");
    println!("False starts are a fail and you'll have to go back to the menu.");
    println!("Press ENTER to continue...");
    globalfunctions::take_empty_input();
    globalfunctions::clear_screen();

    println!("Wait..");
    let time = rand::rng().random_range(1000..5000);
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input);
    let _ = tx.send(input); // send the input back to the main thread
    });

    match rx.recv_timeout(Duration::from_millis(time)) {
        Ok(user_input) => {
            println!("You interrupted the wait with: {}", user_input.trim());
        }
        Err(_) => {
            println!("Time's up! No input received.");
        }
    }
}