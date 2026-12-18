use crate::{chess_move::{ChessMove, Flag}, piece::PieceType};

pub fn check_sq_in_board(rank: i8, file: i8) -> bool {
    (0 <= rank && rank < 8) && (0 <= file && file < 8)
}

pub fn rank_and_file_to_square(rank: u8, file: u8) -> u8 {
    rank * 8 + file
}

pub fn square_to_string(square: u8) -> String {
    let mut str_square: String = String::new();
    str_square.push((square % 8 + b'a') as char);
    str_square.push((square / 8 + b'1') as char);
    str_square
}

pub fn flag_to_string(flag: Option<Flag>) -> String {
    match flag {
        None => String::new(),
        Some(Flag::EnPassant) => String::from(""),
        Some(Flag::Castle) => String::from(""),
        Some(Flag::Promotion(PieceType::Bishop)) => String::from("b"),
        Some(Flag::Promotion(PieceType::King)) => String::from("k"),
        Some(Flag::Promotion(PieceType::Queen)) => String::from("q"),
        Some(Flag::Promotion(PieceType::Rook)) => String::from("k"),
        Some(Flag::Promotion(PieceType::Knight)) => String::from("n"),
        Some(Flag::Promotion(PieceType::Pawn)) => String::from(""),
    }
}

pub fn chess_moves_to_string(chess_moves: &Vec<ChessMove>) -> String{
    let mut str_chess_moves = String::from("");
    let mut index = 1;
    for chess_move in chess_moves {
        str_chess_moves.push_str(&index.to_string());
        str_chess_moves.push_str(" ");
        str_chess_moves.push_str(&chess_move.to_string());
        str_chess_moves.push_str("\n");
        index += 1;
    }
    str_chess_moves
}

pub fn mirror_fen(fen: &str) -> String {
    let mut start_index: usize = 0;
    let mut end_index: usize = 0;
    let mut ranks: Vec<String> = vec![];
    for _ in 0..7 {
        while fen.chars().nth(end_index) != Some('/') {
            end_index += 1;
        }
        let mut rank = String::from("");
        for c in fen[start_index..end_index].chars() {
            if c.is_lowercase() {
                rank.push(c.to_ascii_uppercase());
            } else {
                rank.push(c.to_ascii_lowercase());
            }
        }

        ranks.insert(0, rank.to_string());
        end_index += 1;
        start_index = end_index;
    }
    
    while fen.chars().nth(end_index) != Some(' ') {
        end_index += 1;
    }
    let mut rank = String::from("");
    for c in fen[start_index..end_index].chars() {
        if c.is_lowercase() {
            rank.push(c.to_ascii_uppercase());
        } else {
            rank.push(c.to_ascii_lowercase());
        }
    }


    ranks.insert(0, rank.to_string());
    
    let mut mirrored_fen = String::from("");
    for rank_index in 0..7 {
        mirrored_fen.push_str(&ranks[rank_index].to_string());
        mirrored_fen.push_str("/");
    }
    mirrored_fen.push_str(&ranks[7].to_string());
    mirrored_fen.push_str(&fen[end_index..fen.len()].to_string());

    mirrored_fen
}