use crate::clear_screen;

type Board<'a> = [[&'a str; 3]; 3];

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

fn end_game_check<'a>(board: &mut Board<'a>) -> Option<i32> {
    let moves: [&str; 2] = ["x", "o"];

    for move_type in moves{
        let score = if move_type == "x" {-10} else {10};
        for i in 0..3 {
            // horizontal checks
            if board[i][0] == move_type && board[i][1] == move_type && board[i][2] == move_type {return Some(score)}
    
            // vertical checks
            if board[0][i] == move_type && board[1][i] == move_type && board[2][i] == move_type {return Some(score)}
        }

        // diagonal checks
        if board[0][0] == move_type && board[1][1] == move_type && board[2][2] == move_type {return Some(score)}
        if board[2][0] == move_type && board[1][1] == move_type && board[0][2] == move_type {return Some(score)}
    }

    for row in board.iter() {
        for tile in row.iter() {
            if *tile != "x" && *tile != "o" {
                return None;
            }
        }
    }
    
    Some(0)
}

fn make_move<'a>(move_type: &'a str, mut tile: usize, board: &mut Board<'a>) -> bool {
    if tile < 1 || tile > 9 {std::process::exit(0)}

    tile -= 1;
    let row = tile / 3;
    let column = tile % 3;

    if board[row][column] == "o" || board[row][column] == "x" {
        return false;
    } else {
        board[row][column] = move_type;
        return true
    }
}

fn bot_move<'a>(board: &mut Board<'a>) {
    let mut best_score = i32::MIN;
    let mut best_move = Some((0, 0));
    fn minimax<'a>(board: &mut Board<'a>, maximizing: bool, depth: i32) -> i32 {
        let score = end_game_check(board);

        if score == Some(10) {
            return 10 - depth;
        } else if score == Some(-10) {
            return -10 + depth;
        } else if score == Some(0) {
            return 0;
        }

        let mut best = if maximizing {i32::MIN} else {i32::MAX} ;
            for row in 0..3 {
                for column in 0..3 {
                    if board[row][column] != "x" && board[row][column] != "o" {
                        let saved = board[row][column];
                        board[row][column] = if maximizing {"o"} else {"x"};

                        let evaluation = minimax(board, !maximizing, depth + 1);
                        board[row][column] = saved;

                        best = if maximizing {best.max(evaluation)} else {best.min(evaluation)};
                    }
                }
            }

        best
    }

    for row in 0..3 {
        for column in 0..3 {
            if board[row][column] != "o" && board[row][column] != "x" {
                let saved = board[row][column];
                board[row][column] = "o";

                let score = minimax(board, false, 0);
                board[row][column] = saved;

                if score > best_score {
                    best_score = score;
                    best_move = Some((row, column));
                }
            }
        }
    }

    if let Some((row, column)) = best_move {
        board[row][column] = "o";
    }
}

pub fn main() {
    use text_io;
    use std::io::{self, Write};
    
    let row1: [&str; 3] = ["1", "2", "3"];
    let row2: [&str; 3] = ["4", "5", "6"];
    let row3: [&str; 3] = ["7", "8", "9"];
    let mut board: Board = [row1, row2, row3];
    let mut turn: i32 = 1;

    while end_game_check(&mut board) == None {
        clear_screen();
        print_board(board, if turn == 1 {true} else {false});

        if turn % 2 == 1 {
            println!("Input a number from 1-9");
            loop {
                let input: usize = text_io::read!();

                if make_move("x", input, &mut board) {
                    break;
                } else {
                    println!("That square is taken or invalid. Try again");
                }
            }
        } else {
            bot_move(&mut board);
        }

        turn += 1;
    }

    clear_screen();
    print_board(board, false);

    if end_game_check(&mut board) == Some(0) {
        println!("You tied!");
    } else {
        if end_game_check(&mut board) == Some(-10) {
            println!("You won!");
        } else {
            println!("You lost..");
        }
    }

    println!("Hit ENTER to continue");
    let _ = io::stdout().flush(); // makes sure the prompt shows up right away
    let mut pause = String::new();
    let _ = io::stdin().read_line(&mut pause);
}