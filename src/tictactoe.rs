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

fn winner_check<'a>(board: &mut Board<'a>) -> &'a str {
    let moves: [&str; 2] = ["x", "o"];

    for move_type in moves {
        for i in 0..3 {
            // horizontal checks
            if board[i][0] == move_type && board[i][1] == move_type && board[i][2] == move_type {return move_type}
    
            // vertical checks
            if board[0][i] == move_type && board[1][i] == move_type && board[2][i] == move_type {return move_type}
        }

        // diagonal checks
        if board[0][0] == move_type && board[1][1] == move_type && board[2][2] == move_type {return move_type}
        if board[2][0] == move_type && board[1][1] == move_type && board[2][0] == move_type {return move_type}
    }

    "-"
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
    fn check_row_column_monopoly<'a>(board: &mut Board<'a>) {
        for i in 0..3 {
            let mut row_distribution = Distribution{exes: 0, ohs: 0};
            let mut column_distribution = Distribution{exes: 0, ohs: 0};

            for j in 0..3 {
                // horizontal checks
                if board[i][j] == "x" {
                    row_distribution.exes += 1
                } else if board[i][j] == "o" {
                    row_distribution.ohs += 1
                }
                
                // vertical checks
                if board[j][i] == "x" {
                    column_distribution.exes += 1
                } else if board[j][i] == "o" {
                    column_distribution.ohs += 1
                }
            }

            // place o to block win - horizontal
            if row_distribution.exes == 2 && row_distribution.ohs == 0 {
                for j in 0..3 {
                    if board[i][j] != "x" {
                        let tile = (i * 3) + j + 1;
                        make_move("o", tile, board);
                        break
                    }
                }
                return;
            }

            // place o to block win - vertical
            if column_distribution.exes == 2 && column_distribution.ohs == 0 {
                for j in 0..3 {
                    if board[j][i] != "x" {
                        let tile = (j * 3) + i + 1;
                        make_move("o", tile, board);
                        break
                    }
                }
                return;
            }
        }
    }

    fn check_for_forks<'a>(board: &mut Board<'a>) {

    check_row_column_monopoly(board);
}

pub fn main() {
    use text_io;
    let row1: [&str; 3] = ["1", "2", "3"];
    let row2: [&str; 3] = ["4", "5", "6"];
    let row3: [&str; 3] = ["7", "8", "9"];
    let mut board: Board = [row1, row2, row3];
    let mut turn: i8 = 1;

    while winner_check(&mut board) == "-" && turn <= 9 {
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
        if winner_check(&mut board) == "x" {
            println!("You won!");
        } else {
            println!("You lost..");
        }
    }

    println!("Hit ENTER to continue");
    //text_io::read!();
}