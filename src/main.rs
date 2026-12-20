// import the games
mod tictactoe;
mod reactiontimetest;
mod blackjack;
mod numberguesser;
mod wordscramble;
mod globalfunctions;

fn main() {
    loop {
        use text_io;

        globalfunctions::clear_screen();
        println!("==== Welcome to *Terminal Minigames* ====");
        println!("A collection of minigames remade to be played in the terminal!");
        println!("Insert a number for the game you'd like to play\n");

        println!("== Games ==");
        println!("1. Tic-Tac-Toe");
        println!("2. Blackjack");
        println!("3. Number Guesser");
        println!("4. Word Scramble\n");

        println!("== Other ==");
        println!("5. Reaction Time Test");
        println!("0. Exit Terminal Minigames");

        let input: i8 = text_io::read!();
        globalfunctions::clear_screen();
    
        match input {
            1 => tictactoe::main(),
            2 => blackjack::main(),
            3 => numberguesser::main(),
            4 => wordscramble::main(),
            5 => reactiontimetest::main(),
            _ => std::process::exit(0)
        }
    }
}
