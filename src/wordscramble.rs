use rand::{RngExt, seq::SliceRandom};
use crate::globalfunctions;

fn scramble_word(target_word: &str) -> String {
    let mut output = String::new();
    let mut word_letters: Vec<Option<char>> = Vec::new();

    for i in 0..target_word.len() {word_letters.push(target_word.chars().nth(i));}
    word_letters.shuffle(&mut rand::rng());
    for letter in word_letters.iter() {output.push(letter.unwrap());}

    while output == target_word.to_string() {
        for i in 0..target_word.len() {word_letters.push(target_word.chars().nth(i));}
        word_letters.shuffle(&mut rand::rng());
        for letter in word_letters.iter() {output.push(letter.unwrap());}
    }

    output
}

pub fn main() {
    use text_io;
    let possible_words = ["ABOUT", "AFTER", "AGAIN", "APPLE", "BEACH", "BEAUTY", "BECAUSE", "BEFORE", "BETTER", "BIRTH", "BLACK", "BLOOD", "BOARD", "BRAIN", "BREAD", "BREAK", "BRING", "BROTHER", "BROWN", "BUILD", "CARRY", "CAUSE", "CHAIR", "CHANGE", "CHILD", "CHOICE", "CIRCLE", "CLEAN", "CLEAR", "CLOSE", "CLOUD", "COLOR", "COULD", "COUNT", "COVER", "DANCE", "DARK", "DEATH", "DREAM", "DRINK", "DRIVE", "EARTH", "EARLY", "EIGHT", "ENJOY", "EVERY", "FAMILY", "FIELD", "FIGHT", "FINAL", "FIRST", "FLOOR", "FOOD", "FRIEND", "FRONT", "GARDEN", "GLASS", "GOING", "GREAT", "GREEN", "GROUND", "GROUP", "HAPPY", "HEART", "HOUSE", "HUMAN", "IMAGE", "LARGE", "LEARN", "LIGHT", "MONEY", "MORNING", "MOTHER", "MUSIC", "NIGHT", "PAPER", "PLACE", "PLANT", "POINT", "POWER", "SCHOOL", "SMALL", "SMILE", "WATER", "WORLD", "TABLE", "TIGER", "TRAIN", "TRAVEL", "UNDER", "VOICE", "WOMAN", "WRITE", "YOUNG", "BOTTLE", "BUTTON", "CAMERA", "DOCTOR", "FLOWER", "MARKET", "WINDOW"];
    println!("==== Word Scramble ====");
    println!("A random word will appear scrambled");
    println!("You win when you unscramble it!");
    println!("Press ENTER to start");
    globalfunctions::take_empty_input();

    let target_word = possible_words[rand::rng().random_range(0..(possible_words.len()))];
    let mut scrambled_word = scramble_word(target_word);

    let mut input = String::new();
    let mut tries = 0;

    globalfunctions::clear_screen();
    println!("The scrambled word is {}", scrambled_word);

    while input.to_uppercase() != target_word {
        input = text_io::read!();

        if input.to_uppercase() != target_word {
            if input.to_uppercase() == "SCRAMBLE" {
                scrambled_word = scramble_word(target_word);
                println!("Word Scrambled! The new scramble is {}!", scrambled_word)
            } else {
                tries += 1;
                println!("Not quite right. Try again");
                println!("Hint: Type 'Scramble' in order to shuffle the letters")
            }
        }
    }

    println!("The word was {}!\nYou got it in {} tries", target_word, tries);
    println!("Press ENTER to continue..");
    globalfunctions::take_empty_input();
}