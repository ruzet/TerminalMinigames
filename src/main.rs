pub fn clear_screen() {print!("\x1B[2J\x1B[1;1H");}

// import the games
mod tictactoe;

fn main() {
    loop {
        use text_io;

        clear_screen();
        println!("Welcome to *Terminal Minigames*");
        println!("Insert a number for the game you'd like to play");
        println!("1. Tic-Tac-Toe");

        let input: i8 = text_io::read!();

        clear_screen();
    
        match input {
            1 => tictactoe::main(),
            _ => std::process::exit(0)
        }
    }
}
