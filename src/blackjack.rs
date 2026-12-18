use crate::globalfunctions;
use rand::seq::SliceRandom;

fn get_formatted_hand(hand: &Vec<(&str, &str)>) -> String {
    let mut output = String::new();
    let mut i = 0;
    
    for card in hand {
        i += 1;
        output.push_str(card.0);
        output.push_str(card.1);
        if i != hand.len() {output.push_str(" | ")}
    }

    output
}

fn get_hand_value(hand: Vec<(&str, &str)>) -> i8 {
    let mut output = 0;

    for card in &hand {
        let card_value: i8 = match card.0 {
            "A" => 0,
            "K" => 10,
            "Q" => 10,
            "J" => 10,
            _ => card.0.parse::<i8>().expect("idfk")
        };

        output += card_value;
    }

    for card in &hand {
        if card.0 == "A" {
            if output + 11 > 21 {
                output += 1;
            } else {
                output += 11;
            }
        }
    }

    output
}

pub fn main() {
    let suits: [&str; 4] = ["♤", "♡", "♢", "♧"];
    let ranks: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];

    let mut deck: Vec<(&str, &str)> = Vec::with_capacity(52);
    let mut dealer_hand: Vec<(&str, &str)> = Vec::new();
    let mut player_hand: Vec<(&str, &str)> = Vec::new();

    for suit in suits {
        for rank in ranks {
            deck.push((rank, suit));
        }
    }

    deck.shuffle(&mut rand::rng());

    dealer_hand.push(deck.pop().unwrap());
    dealer_hand.push(deck.pop().unwrap());
    player_hand.push(deck.pop().unwrap());

    let mut mystery_output = String::new();
    mystery_output.push_str(dealer_hand[0].0);
    mystery_output.push_str(dealer_hand[0].1);
    mystery_output.push_str(" | ?");

    println!("Dealer's hand: {:?}", mystery_output);
    println!("Your hand: {:?}", get_formatted_hand(&player_hand));
    println!("----------------------------");
    get_hand_value(player_hand);

    globalfunctions::take_empty_input();
}