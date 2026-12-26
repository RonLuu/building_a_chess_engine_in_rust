use crate::{
    constants::{MATE, Score},
    piece::Color,
    position::Position,
    chess_move::ChessMove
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
            return MATE;
        } else if current_side == Color::White
            && board.is_square_attacked(white_king_sq, attack_side)
        {
            return -MATE;
        }
    }

    return 0;
}

fn get_white_value(position: &mut Position, depth: u8, num_of_node: &mut u32) -> Score {
    let mut white_value = -i32::MAX;
    let legal_moves = position.generate_legal_moves();
    for chess_move in legal_moves {
        let undo_info = position.make_move(&chess_move);
        let new_white_value = get_value(position, depth - 1, num_of_node);
        white_value = white_value.max(new_white_value);
        position.unmake_move(&chess_move, &undo_info);
    }
    return white_value;
}

fn get_black_value(position: &mut Position, depth: u8, num_of_node: &mut u32) -> Score {
    let mut black_value = i32::MAX;
    let legal_moves = position.generate_legal_moves();
    for chess_move in legal_moves {
        let undo_info = position.make_move(&chess_move);
        let new_black_value = get_value(position, depth - 1, num_of_node);
        black_value = black_value.min(new_black_value);
        position.unmake_move(&chess_move, &undo_info);
    }

    return black_value;
}

pub fn get_value(position: &mut Position, depth: u8, num_of_node: &mut u32) -> Score {
    if is_terminal(position) {
        *num_of_node += 1;
        return get_utility(position);
    }

    if depth == 0 {
        *num_of_node += 1;
        return position.evaluate();
    }

    let side = position.game_state.side;
    if side == Color::White {
        return get_white_value(position, depth, num_of_node);
    } else {
        return get_black_value(position, depth, num_of_node);
    }
}

pub fn get_best_move(position: &mut Position, depth: u8, num_of_node: &mut u32) -> Option<ChessMove> {
    let depth = depth.max(1);
    let legal_moves = position.generate_legal_moves();
    if legal_moves.is_empty() {
        return None;
    }

    let side = position.game_state.side;
    let mut best_move = None;
    let mut best_score = -i32::MAX;
    for chess_move in legal_moves {
        let undo_info = position.make_move(&chess_move);
        let current_score = get_value(position, depth - 1, num_of_node) * Color::get_sign(side);

        if current_score > best_score {
            best_move = Some(chess_move);
            best_score = current_score;
        }

        position.unmake_move(&chess_move, &undo_info);
    }

    best_move
}
