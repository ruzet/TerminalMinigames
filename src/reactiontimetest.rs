use std::io;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;
use rand::RngExt;
use crate::globalfunctions::{clear_screen, take_empty_input};

pub fn main() {
    println!("==== Reaction Time Test ====");
    println!("You'll wait until the text says *GO* to press [ENTER].");
    println!("False starts are a fail and you'll have to go back to the menu.");
    println!("Press ENTER to continue...");
    take_empty_input();
    clear_screen();

    println!("Wait..");
    let time = rand::rng().random_range(1000..5000);
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);
        let _ = tx.send(input);
    });

    match rx.recv_timeout(Duration::from_millis(time)) {
        Ok(_user_input) => {
            println!("You false started..");
            println!("Press ENTER to continue..");
            take_empty_input();
            return
        }

        Err(_) => {
            clear_screen();
            println!("GO!!!");
            let new_stopwatch = stopwatch::Stopwatch::start_new();
            let _ = rx.recv();
            println!("Your reaction time is {}ms!", new_stopwatch.elapsed_ms());
            println!("Press ENTER to continue..");
            take_empty_input();
            return
        }
    }
}