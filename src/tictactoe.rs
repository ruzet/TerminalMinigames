use crate::clear_screen;

type Board<'a> = [[&'a str; 3]; 3];
struct Distribution{
    exes: i8,
    ohs: i8
}

fn print_board(board: Board, first_time: bool) {
    for (row_id, row) in board.iter().enumerate() {
        for (column_id, tile) in row.iter().enumerate() {
            if first_time || *tile == "o" || *tile == "x" {
                print!("{tile}")
            } else {
                print!("-")
            };

            if column_id != 2 {
                print!("|")
            } else {
                print!("\n")
            }
        }

        if row_id != 2 {
            println!("-----")
        } else {
            print!("\n")
        };
    }
}

fn winner_check<'a>(board: &mut Board<'a>, bot: bool) -> i16 {
    let mut score: i16 = 0;

    for i in 0..3 {
        // horizontal checks
        if board[i][0] == "x" && board[i][1] == "x" && board[i][2] == "x" {score = -10}
    
        // vertical checks
        if board[0][i] == "x" && board[1][i] == "x" && board[2][i] == "x" {score = -10}
    }

    // diagonal checks
    if board[0][0] == "x" && board[1][1] == "x" && board[2][2] == "x" {score = -10}
    if board[2][0] == "x" && board[1][1] == "x" && board[2][0] == "x" {score = -10}
    if bot == true {score = score * -1}
    
    score
}

fn make_move<'a>(move_type: &'a str, mut tile: usize, board: &mut Board<'a>) {
    if tile < 1 || tile > 9 {std::process::exit(0)}

    tile -= 1;
    let row = tile / 3;
    let column = tile % 3;

    if board[row][column] == "o" || board[row][column] == "x" {
        return;
    } else {
        board[row][column] = move_type;
    }
}

fn bot_move<'a>(board: &mut Board<'a>) {
    fn minimax<'a>(board: &mut Board<'a>, maximizing: bool) {

    }
}

pub fn main() {
    use text_io;
    let row1: [&str; 3] = ["1", "2", "3"];
    let row2: [&str; 3] = ["4", "5", "6"];
    let row3: [&str; 3] = ["7", "8", "9"];
    let mut board: Board = [row1, row2, row3];
    let mut turn: i8 = 1;

    while winner_check(&mut board, false) == 0 && turn <= 9 {
        clear_screen();
        print_board(board, if turn == 1 {true} else {false});

        if turn % 2 == 1 {
            println!("Input a number from 1-9");
            let input = text_io::read!();
            make_move("x", input, &mut board);
        } else {
            bot_move(&mut board);
        }

        turn += 1;
    }

    clear_screen();

    if turn > 9 {
        println!("You tied!");
    } else {
        if winner_check(&mut board, false) == 10 {
            println!("You won!");
        } else {
            println!("You lost..");
        }
    }

    println!("Hit ENTER to continue");
    //text_io::read!();
}