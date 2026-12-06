use crate::piece::Piece;
use std::fmt;

pub struct UndoInfo {
    pub castle_right: u8,
    pub en_pass_sq: u8,
    pub half_move: u8,
    pub captured_piece: Option<Piece>,
}

impl UndoInfo {
    pub fn new(
        castle_right: u8,
        en_pass_sq: u8,
        half_move: u8,
        captured_piece: Option<Piece>,
    ) -> Self {
        Self {
            castle_right,
            en_pass_sq,
            half_move,
            captured_piece,
        }
    }
}

impl fmt::Display for UndoInfo {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut undo_info_string: String = String::new();
        undo_info_string.push_str("\nCastle right: ");
        undo_info_string.push_str(&(self.castle_right.to_string()));

        undo_info_string.push_str("\nEn passant square: ");
        undo_info_string.push_str(&self.en_pass_sq.to_string());

        undo_info_string.push_str("\nHalf moves: ");
        undo_info_string.push_str(&self.half_move.to_string());

        undo_info_string.push_str("\nCaptured piece: ");
        match self.captured_piece {
            None => undo_info_string.push_str("None"),
            Some(piece) => undo_info_string.push_str(&piece.to_string())
        };        

        write!(f, "{}", undo_info_string)
    }
}