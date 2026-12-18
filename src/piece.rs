use std::fmt;
use crate::constants::{BISHOP_VALUE, KING_VALUE, KNIGHT_VALUE, PAWN_VALUE, PIECE_SQUARE_TABLE, QUEEN_VALUE, ROOK_VALUE};

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub enum Color {
    Black,
    White
}

impl Color {
    pub fn get_sign(color: Color) -> i32 {
        if color == Color::White {
            return 1;
        } else {
            return -1;
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Color::Black => write!(f, "Black"),
            Color::White => write!(f, "White"),
        }
    }
}

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub enum PieceType {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King
}

impl PieceType {
    pub fn get_piece_value(piece_type: PieceType) -> i16 {
        match piece_type {
            PieceType::Pawn => PAWN_VALUE,
            PieceType::Rook => ROOK_VALUE,
            PieceType::Bishop => BISHOP_VALUE,
            PieceType::Knight => KNIGHT_VALUE,
            PieceType::Queen => QUEEN_VALUE,
            PieceType::King => KING_VALUE,
        }
    }
    
    pub fn get_piece_index(piece_type: PieceType) -> usize {
        match piece_type {
            PieceType::Pawn => 0,
            PieceType::Knight => 1,
            PieceType::Bishop => 2,
            PieceType::Rook => 3,
            PieceType::Queen => 4,
            PieceType::King => 5,
        }
    }
}

impl fmt::Display for PieceType {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            PieceType::Pawn => write!(f, "Pawn"),
            PieceType::Knight => write!(f, "Knight"),
            PieceType::Bishop => write!(f, "Bishop"),
            PieceType::Rook => write!(f, "Rook"),
            PieceType::Queen => write!(f, "Queen"),
            PieceType::King => write!(f, "King"),
        }
    }
}

#[derive(Eq, PartialEq, Clone, Copy, Debug)]
pub struct Piece {
    pub piece_type: PieceType,
    pub color: Color
}

impl Piece {
    pub fn get_piece_from_char(c: char) -> Piece {
        match c {
            'r' => Piece {piece_type: PieceType::Rook, color: Color::Black},
            'R' => Piece {piece_type: PieceType::Rook, color: Color::White},
            
            'b' => Piece {piece_type: PieceType::Bishop, color: Color::Black},
            'B' => Piece {piece_type: PieceType::Bishop, color: Color::White},
            
            'n' => Piece {piece_type: PieceType::Knight, color: Color::Black},
            'N' => Piece {piece_type: PieceType::Knight, color: Color::White},
            
            'p' => Piece {piece_type: PieceType::Pawn, color: Color::Black},
            'P' => Piece {piece_type: PieceType::Pawn, color: Color::White},
            
            'q' => Piece {piece_type: PieceType::Queen, color: Color::Black},
            'Q' => Piece {piece_type: PieceType::Queen, color: Color::White},
            
            'k' => Piece {piece_type: PieceType::King, color: Color::Black},
            'K' => Piece {piece_type: PieceType::King, color: Color::White},

            _ => panic!("Illegal FEN: Wrong character piece")
        }
    }

    pub fn get_place_value(piece: Piece, row: usize, col: usize) -> i16 {
        let row_table = if piece.color == Color::White { 7 - row } else { row };
        let col_table = col;
        let piece_index = PieceType::get_piece_index(piece.piece_type);
        return PIECE_SQUARE_TABLE[piece_index][row_table][col_table]
    }
}

impl fmt::Display for Piece {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match (self.color, self.piece_type) {
            (Color::White, PieceType::Pawn) => write!(f, "P"),
            (Color::White, PieceType::Bishop) => write!(f, "B"),
            (Color::White, PieceType::Knight) => write!(f, "N"),
            (Color::White, PieceType::Rook) => write!(f, "R"),
            (Color::White, PieceType::Queen) => write!(f, "Q"),
            (Color::White, PieceType::King) => write!(f, "K"),
            (Color::Black, PieceType::Pawn) => write!(f, "p"),
            (Color::Black, PieceType::Bishop) => write!(f, "b"),
            (Color::Black, PieceType::Knight) => write!(f, "n"),
            (Color::Black, PieceType::Rook) => write!(f, "r"),
            (Color::Black, PieceType::Queen) => write!(f, "q"),
            (Color::Black, PieceType::King) => write!(f, "k"),
        }               
    }
}