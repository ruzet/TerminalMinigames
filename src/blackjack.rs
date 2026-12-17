//use crate::globalfunctions;

use rand::seq::SliceRandom;

pub fn main() {
    let suits: [&str; 4] = ["♤", "♡", "♢", "♧"];
    let ranks: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];

    let mut deck: Vec<(&str, &str)> = Vec::with_capacity(52);
    let mut dealer_hand: Vec<(&str, &str)> = Vec::new();
    let mut player_hand: Vec<(&str, &str)> = Vec::new();

    for suit in suits {
        for rank in ranks {
            deck.push((rank, suit));
            println!("{}", rank.to_string() + suit)
        }
    }

    deck.shuffle(&mut rand::rng());

    dealer_hand.push(deck.pop().unwrap());
    dealer_hand.push(deck.pop().unwrap());
    player_hand.push(deck.pop().unwrap());

    println!("Dealer's hand: {:?}", dealer_hand);
    println!("Your hand: {:?}", dealer_hand);
}