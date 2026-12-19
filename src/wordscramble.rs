use rand::{RngExt, seq::SliceRandom};
use crate::globalfunctions;

pub fn main() {
    use text_io;
    let possible_words = [
        "WORDLE"
    ];
    println!("==== Word Scramble ====");
    println!("A random word will appear scrambled");
    println!("You win when you unscramble it!");
    println!("Press ENTER to start");
    globalfunctions::take_empty_input();

    let target_word = possible_words[rand::rng().random_range(0..(possible_words.len()))];
    let mut word_letters: Vec<Option<char>> = Vec::new();
    let mut scrambled_word = String::new();
    
    for i in 0..target_word.len() {word_letters.push(target_word.chars().nth(i));}
    word_letters.shuffle(&mut rand::rng());
    for letter in word_letters.iter() {scrambled_word.push(letter.unwrap());}

    let mut input = String::new();
    let mut tries = 0;

    println!("The scrambled word is {}", scrambled_word);

    while input.to_uppercase() != target_word {
        tries += 1;
        globalfunctions::clear_screen();
        input = text_io::read!();

        if input.to_uppercase() != target_word {println!("Not quite right. Try again")}
    }

    println!("The word was {}!\nYou got it in {} tries", target_word, tries);
    println!("Press ENTER to continue..");
    globalfunctions::take_empty_input();
}