
use crate::{
    board::Board,
    piece::{Color, PieceType},
    position::Position,
};

type Score = i32;

impl Position {
    pub fn evaluate(&self) -> Score {
        let mut score: Score = 0;
        let board: &Board = &self.board;
        for row in 0..8 {
            for col in 0..8 {
                let square = col + row * 8;
                match board.get_piece_from_square(square) {
                    None => {}
                    Some(piece) => {
                        let sign: Score = Color::get_sign(piece.color);
                        let value = PieceType::get_value(piece.piece_type) as i32;

                        score += sign * (value as Score)
                    }
                }
            }
        }

        score
    }
}
