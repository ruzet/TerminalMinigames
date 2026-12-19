use rand::{RngExt, seq::SliceRandom};
use crate::globalfunctions;

pub fn main() {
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
    
    for i in 0..target_word.len() {
        word_letters.push(target_word.chars().nth(i));
    }

    word_letters.shuffle(&mut rand::rng());

    for letter in word_letters.iter() {
        println!("{:?}", letter)
    }
}