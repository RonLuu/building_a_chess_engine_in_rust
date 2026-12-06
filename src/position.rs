use core::panic;
use std::fmt;

use crate::{
    board::Board, chess_move::ChessMove, game_state::{GameState}, piece::{Color, Piece, PieceType}, undo_info::UndoInfo,
};

const FEN: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[derive(Debug, Clone, PartialEq)]
pub struct Position {
    pub board: Board,
    pub game_state: GameState,
}

impl Position {
    pub fn new() -> Self {
        Self::new_with_fen(FEN)
    }

    pub fn new_with_fen(fen: &str) -> Self {
        let (board_fen, game_state_fen) = Self::split_fen(fen);
        let (w_king_sq, b_king_sq) = Self::find_king_sq(board_fen);

        Self {
            board: Board::new_with_fen(board_fen),
            game_state: GameState::new_with_fen(game_state_fen, w_king_sq, b_king_sq),
        }
    }

    fn split_fen(fen: &str) -> (&[u8], &[u8]) {
        let mut byte_index: usize = 0;
        let byte_fen = fen.as_bytes();

        while byte_fen[byte_index] != b' ' {
            byte_index += 1
        }

        (&byte_fen[..byte_index], &byte_fen[byte_index + 1..])
    }

    fn find_king_sq(board_fen: &[u8]) -> (u8, u8) {
        let (mut w_king_sq, mut b_king_sq) = (64, 64);
        let mut byte_index: usize = 0;

        let mut col: u8 = 0;
        for rank in (0..=7).rev() {
            while byte_index < board_fen.len() && board_fen[byte_index] != b'/' {
                if board_fen[byte_index].is_ascii_digit() {
                    col += (board_fen[byte_index] - b'0') as u8;
                } else {
                    let c = board_fen[byte_index] as char;
                    let piece = Piece::get_piece_from_char(c);
                    if piece.piece_type == PieceType::King {
                        if piece.color == Color::White {
                            w_king_sq = rank * 8 + col;
                        } else {
                            b_king_sq = rank * 8 + col;
                        }
                    }
                    col += 1
                }
                byte_index += 1;
            }
            col = 0;
            byte_index += 1;
        }

        (w_king_sq, b_king_sq)
    }

    pub fn apply_move(&self, chess_move: &ChessMove) -> Position {
        let mut new_position = self.clone();
        let new_board = &mut new_position.board;
        let new_game_state = &mut new_position.game_state;

        let from_square = chess_move.from;
        let to_square = chess_move.to;
        let flag = chess_move.flag;

        let from_piece = match new_board.get_piece_from_square(from_square as usize) {
            None => panic!("There should be a piece here"),
            Some(piece) => piece
        };

        let is_captured = new_board
            .get_piece_from_square(to_square as usize)
            .is_some();

        new_game_state.apply_move(from_square, to_square, from_piece, is_captured);
        new_board.apply_move(from_square, to_square, flag, from_piece);
        new_position
    }

    pub fn make_move(&mut self, chess_move: &ChessMove) -> UndoInfo {
        let game_state = &mut self.game_state;
        let board = &mut self.board;

        let from_square = chess_move.from;
        let to_square = chess_move.to;

        let captured_piece = board.get_piece_from_square(to_square as usize);
        let undo_info = UndoInfo::new(
            game_state.castle_right,
            game_state.en_pass_sq,
            game_state.half_move,
            captured_piece,
        );
        
        let is_captured = match captured_piece {
            None => false,
            Some(_piece) => true
        };
        
        let from_piece = match board.get_piece_from_square(from_square as usize) {
            None => panic!("There should be a piece here"),
            Some(piece) => piece,
        };

        game_state.apply_move(from_square, to_square, from_piece, is_captured);
        board.apply_move(from_square, to_square, chess_move.flag, from_piece);

        return undo_info;
    }

    pub fn unmake_move(&mut self, chess_move: &ChessMove, undo_info: &UndoInfo) {
        let game_state = &mut self.game_state;
        let board = &mut self.board;
        
        let from_square = chess_move.from;
        let to_square = chess_move.to;

        let to_piece = match board.get_piece_from_square(to_square as usize) {
            Some(piece) => piece,
            None => panic!("There should be a piece here")
        };
        
        let prev_en_pass_sq = undo_info.en_pass_sq;
        let prev_half_move= undo_info.half_move;
        let prev_castle_right = undo_info.castle_right;
        let prev_captured_piece = undo_info.captured_piece;

        game_state.unapply_move(from_square, to_piece, prev_en_pass_sq, prev_half_move, prev_castle_right);
        board.unapply_move(from_square, to_square, chess_move.flag, to_piece, prev_captured_piece);
    }
}

impl fmt::Display for Position {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "{}{}", self.board, self.game_state)
    }
}
