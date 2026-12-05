mod piece;
mod board;
mod game_state;
mod position;
mod chess_move;
mod move_gen;
mod attack;
mod util;
mod constants;
mod perft;
mod undo_info;


use crate::{chess_move::ChessMove, perft::{perft, perft_divide}, position::Position};

fn main() {
    let _pos = Position::new_with_fen("r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1");
    let mut pos = Position::new();
    println!("{}", _pos);
    
    for depth in 1..5 {
        println!("{}", perft(&_pos, depth));
    }
}
