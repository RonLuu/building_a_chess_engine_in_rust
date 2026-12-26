use crate::{
    board::Board,
    piece::{Color, Piece, PieceType},
    position::Position,
    constants::Score
};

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
                        let piece_value = PieceType::get_piece_value(piece.piece_type);
                        let place_value = Piece::get_place_value(piece, row, col);
                        score += sign * (piece_value as Score + place_value as Score)
                    }
                }
            }
        }

        score
    }

    pub fn evaluate_relative(&self) -> Score {
        let side = self.game_state.side;
        let score = Color::get_sign(side) * self.evaluate();
        score
    }
}

#[cfg(test)]
mod tests {
    use crate::{position::{self, Position}, util::mirror_fen};
    #[test]
    fn test_white_pawn_evaluation() {
        let position = Position::new_with_fen("8/8/8/8/8/8/7P/8 w KQkq - 0 1");
        assert_eq!(105, position.evaluate());
        let position = Position::new_with_fen("8/7P/8/8/8/8/8/8 w KQkq - 0 1");
        assert_eq!(150, position.evaluate());
    }

    #[test]
    fn test_black_pawn_evaluation() {
        let position = Position::new_with_fen("8/7p/8/8/8/8/8/8 w KQkq - 0 1");
        assert_eq!(-105, position.evaluate());
        let position = Position::new_with_fen("8/8/8/8/8/8/7p/8 w KQkq - 0 1");
        assert_eq!(-150, position.evaluate());
    }

    #[test]
    fn test_white_asymmetric_evaluation() {
        let position = Position::new_with_fen("1K1k4/1P6/8/8/8/8/r7/2R5 w - - 0 1");
        assert_eq!(105, position.evaluate());
    }

    #[test]
    fn test_black_asymmetric_evaluation() {
        let position = Position::new_with_fen("2r5/R7/8/8/8/8/1p6/1k1K4 w KQkq - 0 1");
        assert_eq!(-105, position.evaluate());
    }

    #[test]
    fn test_evaluation() {
        let fens = [ 
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string(),
            "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -".to_string(),
            "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1".to_string(),
            "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".to_string(),
            "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1".to_string(),
            "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".to_string(),
        ];

        for fen in &fens {
            let position = Position::new_with_fen(fen);
            
            let mirrored_fen = mirror_fen(fen);
            let mirrored_position = Position::new_with_fen(&mirrored_fen);

            assert_eq!(position.evaluate(), -mirrored_position.evaluate())
        }
    }
    
    #[test]
    fn test_evaluation_relative() {
        let fens = [ 
            "1K1k4/1P6/8/8/8/8/r7/2R5 w - - 0 1",
            "1K1k4/1P6/8/8/8/8/r7/2R5 b - - 0 1",
        ];
        let white_position = position::Position::new_with_fen(fens[0]);
        let black_position = position::Position::new_with_fen(fens[1]);
        assert_eq!(white_position.evaluate(), black_position.evaluate());
        assert_eq!(white_position.evaluate(), -black_position.evaluate_relative());
    }
}
