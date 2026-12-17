pub fn clear_screen() {print!("\x1B[2J\x1B[1;1H");}
pub fn take_empty_input() {
    use std::io::{self, Write};
    let _ = io::stdout().flush();
    let mut pause = String::new();
    let _ = io::stdin().read_line(&mut pause);
}