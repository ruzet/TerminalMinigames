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

fn make_move<'a>(move_type: &'a str, mut tile: usize, board: &mut Board<'a>) {
    tile -= 1;
    let row = tile / 3;
    let column = tile % 3;

    println!("row is {} and column is {}", row, column);

    if board[row][column] == "o" || board[row][column] == "x" {
        return;
    } else {
        board[row][column] = move_type;
    }
}

pub fn main() {
    let row1: [&str; 3] = ["1", "2", "3"];
    let row2: [&str; 3] = ["4", "5", "6"];
    let row3: [&str; 3] = ["7", "8", "9"];
    let mut board: Board = [row1, row2, row3];
    //print_board(board, true);
    make_move("x", 3, &mut board);
    make_move("x", 5, &mut board);
    make_move("x", 7, &mut board);
    print_board(board, false);
}