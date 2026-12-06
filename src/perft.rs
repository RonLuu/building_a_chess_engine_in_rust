// use std::process::exit;

use crate::{Position};

pub fn perft(position: &mut Position, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut count = 0;
    let legal_moves = position.generate_legal_moves();
    for legal_move in legal_moves {
        let undo_info = position.make_move(&legal_move);
        count += perft(position, depth - 1);
        position.unmake_move(&legal_move, &undo_info);
    }

    return count;
}

pub fn perft_divide(position: &mut Position, depth: u8) {
    let legal_moves = position.generate_legal_moves();

    for legal_move in legal_moves {
        let mut new_position = position.apply_move(&legal_move);
        let count = perft(&mut new_position, depth - 1);
        println!("{}", count)
    }
}