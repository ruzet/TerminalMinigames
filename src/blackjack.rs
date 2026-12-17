//use crate::globalfunctions;

pub fn main() {
    let suits: [&str; 4] = ["♤", "♡", "♢", "♧"];
    let ranks: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];

    let mut deck: Vec<(&str, &str)> = Vec::with_capacity(52);

    for suit in suits {
        for rank in ranks {
            deck.push((rank, suit));
            println!("{}", rank.to_string() + suit)
        }
    }
}