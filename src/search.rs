use crate::{
    chess_move::ChessMove, constants::{MATE, Score}, piece::{Color, Piece, PieceType::{self, Queen}}, position::Position
};

fn is_terminal(position: &mut Position) -> bool {
    let half_move = position.game_state.half_move;
    let chess_moves = position.generate_legal_moves();
    half_move >= 100 || chess_moves.is_empty()
}

fn get_utility(position: &mut Position) -> Score {
    let chess_move = position.generate_legal_moves();

    let black_king_sq = position.game_state.b_king_sq;
    let white_king_sq = position.game_state.w_king_sq;

    let board = &(position.board);

    let current_side = position.game_state.side;
    let attack_side = if current_side == Color::White {
        Color::Black
    } else {
        Color::White
    };

    if chess_move.is_empty() {
        if current_side == Color::Black && board.is_square_attacked(black_king_sq, attack_side) {
            return -MATE;
        } else if current_side == Color::White && board.is_square_attacked(white_king_sq, attack_side) {
            return -MATE;
        }
    }

    0
}

pub fn nega_max(position: &mut Position, depth: u8, num_of_node: &mut u32) -> Score {
    if is_terminal(position) {
        *num_of_node += 1;
        return get_utility(position);
    }
    
    if depth == 0 {
        *num_of_node += 1;
        return position.evaluate_relative();
    }

    let mut value: Score = -i32::MAX;
    let legal_moves = position.generate_legal_moves();
    for chess_move in legal_moves {
        let undo_info = position.make_move(&chess_move);
        let new_value = -nega_max(position, depth - 1, num_of_node);
        value = value.max(new_value);
        position.unmake_move(&chess_move, &undo_info);
    }

    return value
}

pub fn get_best_move(position: &mut Position, depth: u8, num_of_node: &mut u32) -> Option<ChessMove> {
    let depth = depth.max(1);
    let legal_moves = position.generate_legal_moves();
    if legal_moves.is_empty() {
        return None;
    }

    let mut best_move = None;
    let mut best_score = -i32::MAX;
    for chess_move in legal_moves {
        let undo_info = position.make_move(&chess_move);
        let current_score = -nega_max(position, depth - 1, num_of_node);

        if current_score > best_score {
            best_move = Some(chess_move);
            best_score = current_score;
        }

        position.unmake_move(&chess_move, &undo_info);
    }

    best_move
}
