use crate::globalfunctions;
use rand::seq::SliceRandom;

fn get_formatted_hand(hand: &Vec<(&str, &str)>) -> String {
    let mut output = String::new();
    let mut i = 0;

    for card in hand {
        i += 1;
        output.push_str(card.0);
        output.push_str(card.1);
        if i != hand.len() {
            output.push_str(" | ")
        }
    }

    output
}

fn get_mystery_output(hand: &Vec<(&str, &str)>) -> String {
    let mut mystery_output = String::new();
    mystery_output.push_str(hand[0].0);
    mystery_output.push_str(hand[0].1);
    mystery_output.push_str(" | ?");

    mystery_output
}

fn get_hand_value(hand: &Vec<(&str, &str)>) -> i8 {
    let mut output = 0;

    for card in hand {
        let card_value: i8 = match card.0 {
            "A" => 0,
            "K" => 10,
            "Q" => 10,
            "J" => 10,
            _ => card.0.parse::<i8>().expect("idfk"),
        };

        output += card_value;
    }

    for card in hand {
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

fn end_game_check(player_hand: &Vec<(&str, &str)>, dealer_hand: &Vec<(&str, &str)>, player_stood: bool) -> String {
    let player_value = get_hand_value(player_hand);
    let dealer_value = get_hand_value(dealer_hand);

    if player_value > 21 {
        if dealer_value > 21 {
            // both bust - tie
            return "You both busted, tie!".to_string();
        } else {
            // player bust - lose
            return "You busted, you lose..".to_string();
        }
    } else {
        if player_stood == true {
            if dealer_value > 21 {
                // dealer bust - win
                return "The dealer busted, you win!".to_string();
            } else if dealer_value > player_value {
                // dealer is higher - lose
                return "The dealer had a higher hand value, you lose..".to_string();
            } else if dealer_value == player_value {
                // dealer == player - tie
                return "You both had the same hand value, tie!".to_string();
            } else {
                // player is higher - win
                return "You had a higher hand value, you win!".to_string();
            }
        } else {
            // player is still in - no winner
            return String::new();
        }
    }
}

fn stand<'a>(deck: &mut Vec<(&'a str, &'a str)>, dealer_hand: &mut Vec<(&'a str, &'a str)>) {
    while get_hand_value(dealer_hand) < 17 {
        dealer_hand.push(deck.pop().unwrap());
    }
}

pub fn main() {
    use text_io;
    let suits: [&str; 4] = ["♤", "♡", "♢", "♧"];
    let ranks: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",];

    let mut deck: Vec<(&str, &str)> = Vec::with_capacity(52);
    let mut dealer_hand: Vec<(&str, &str)> = Vec::new();
    let mut player_hand: Vec<(&str, &str)> = Vec::new();
    let mut player_stood: bool = false;

    println!("==== Blackjack ====");

    for suit in suits {
        for rank in ranks {
            deck.push((rank, suit));
        }
    }

    deck.shuffle(&mut rand::rng());

    dealer_hand.push(deck.pop().unwrap());
    dealer_hand.push(deck.pop().unwrap());
    player_hand.push(deck.pop().unwrap());

    while end_game_check(&player_hand, &dealer_hand, player_stood) == String::new() {
        globalfunctions::clear_screen();
        println!("Dealer's hand: {:?} | [?]", get_mystery_output(&dealer_hand));
        println!("Your hand: {:?} | [{}]", get_formatted_hand(&player_hand), get_hand_value(&player_hand));
        println!("----------------------------");
        println!("Do you want to:");
        println!("1. Hit");
        println!("2. Stand");

        loop {
            let input: i8 = text_io::read!();

            match input {
                1 => {
                    player_hand.push(deck.pop().unwrap());
                    if get_hand_value(&player_hand) == 21 {player_stood = true}
                    break;
                }
                2 => {
                    player_stood = true;
                    stand(&mut deck, &mut dealer_hand);
                    break;
                }
                _ => {
                    println!("That's not a valid input. Try again")
                }
            }
        }
    }

    globalfunctions::clear_screen();
    let end_game_output = end_game_check(&player_hand, &dealer_hand, player_stood);
    println!("Dealer's hand: {:?} | [{}]", get_formatted_hand(&dealer_hand), get_hand_value(&dealer_hand));
    println!("Your hand: {:?} | [{}]", get_formatted_hand(&player_hand), get_hand_value(&player_hand));
    println!("----------------------------");
    println!("{}", end_game_output);
    println!("Press ENTER to continue..");

    globalfunctions::take_empty_input();
}
