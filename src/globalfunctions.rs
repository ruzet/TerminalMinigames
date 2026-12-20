
pub fn clear_screen() {clearscreen::clear().expect("cant clear screen or smth")}
pub fn take_empty_input() {
    use std::io::{self, Write};
    let _ = io::stdout().flush();
    let mut pause = String::new();
    let _ = io::stdin().read_line(&mut pause);
}