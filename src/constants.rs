
// pub const END_RANKS:[u8; 2] = [0, 7];
// pub const EN_PASSANT_RANKS:[u8; 2] = [3, 4];
pub const ROOK_SQUARES:[u8; 4] = [0, 7, 56, 63];
pub const WHITE_KING_CASTLE_BIT: u8 = 8;
pub const WHITE_QUEEN_CASTLE_BIT: u8 = 4;
pub const BLACK_KING_CASTLE_BIT: u8 = 2;
pub const BLACK_QUEEN_CASTLE_BIT: u8 = 1;
pub const EMPTY_EN_PASS_SQ: u8 = 64;

pub const PAWN_VALUE: i16 = 100;
pub const ROOK_VALUE: i16 = 500;
pub const KING_VALUE: i16 = 0;
pub const QUEEN_VALUE: i16 = 900;
pub const BISHOP_VALUE: i16 = 300;
pub const KNIGHT_VALUE: i16 = 300;