use crate::position::Position;

pub fn perft_clone(position: &mut Position, depth: u8) -> u64 {
    if depth == 0 {
        return 1;
    }
    let mut count = 0;
    let legal_moves = position.generate_legal_moves();
    for legal_move in legal_moves {
        let mut new_position = position.apply_move(&legal_move);
        count += perft_clone(&mut new_position, depth - 1);
    }

    return count;
}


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
    let mut total_count = 0;
    for legal_move in legal_moves {
        let mut new_position = position.apply_move(&legal_move);
        let count = perft(&mut new_position, depth - 1);
        total_count += count;
        println!("{}: {}", legal_move, count)
    }
    println!("\nNodes searched: {}", total_count)

}


// #[cfg(test)]
// mod tests {
//     use crate::{perft::perft, position::{self, Position}};
//     struct TestId {
//         name: String,
//         fen: String,
//     }
//     struct Parameter {
//         depth: u8,
//         nodes: u64
//     }
//     struct Case {
//         test_id: TestId,
//         parameters: Vec<Parameter>
//     }
    
//     #[test]
//     fn test_perft() {
//         let cases = [
//             Case {
//                 test_id: TestId {
//                     name: "starting".to_string(), 
//                     fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 1, nodes: 20},
//                     Parameter {depth: 2, nodes: 400},
//                     Parameter {depth: 3, nodes: 8902},
//                     Parameter {depth: 4, nodes: 197281},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "kiwipete".to_string(), 
//                     fen: "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 1, nodes: 48},
//                     Parameter {depth: 2, nodes: 2039},
//                     Parameter {depth: 3, nodes: 97862},
//                     Parameter {depth: 4, nodes: 4085603},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_3".to_string(), 
//                     fen: "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 1, nodes: 14},
//                     Parameter {depth: 2, nodes: 191},
//                     Parameter {depth: 3, nodes: 2812},
//                     Parameter {depth: 4, nodes: 43238},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_4".to_string(), 
//                     fen: "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 1, nodes: 6},
//                     Parameter {depth: 2, nodes: 264},
//                     Parameter {depth: 3, nodes: 9467},
//                     Parameter {depth: 4, nodes: 422333},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_4_mirrored".to_string(), 
//                     fen: "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 1, nodes: 6},
//                     Parameter {depth: 2, nodes: 264},
//                     Parameter {depth: 3, nodes: 9467},
//                     Parameter {depth: 4, nodes: 422333},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_5".to_string(), 
//                     fen: "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 1, nodes: 44},
//                     Parameter {depth: 2, nodes: 1486},
//                     Parameter {depth: 3, nodes: 62379},
//                     Parameter {depth: 4, nodes: 2103487},
//                 ]
//             }
//         ];

//         for case in &cases {
//             let name = &case.test_id.name;
//             let fen = &case.test_id.fen;
//             let mut position = Position::new_with_fen(fen);
            
//             for parameter in &case.parameters {
//                 let expected_nodes = parameter.nodes;
//                 let got_nodes = perft(&mut position, parameter.depth);

//                 assert_eq!(got_nodes, expected_nodes, "Fail at {}, depth {}", name, parameter.depth)
//             }
//         }
//     }

//     #[test]
//     #[ignore]
//     fn test_perft_deep() {
//         let cases = [
//             Case {
//                 test_id: TestId {
//                     name: "starting".to_string(), 
//                     fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 5, nodes: 4865609},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "kiwipete".to_string(), 
//                     fen: "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 5, nodes: 193690690},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_3".to_string(), 
//                     fen: "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 5, nodes: 674624},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_4".to_string(), 
//                     fen: "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 5, nodes: 15833292},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_4_mirrored".to_string(), 
//                     fen: "r2q1rk1/pP1p2pp/Q4n2/bbp1p3/Np6/1B3NBn/pPPP1PPP/R3K2R b KQ - 0 1".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 5, nodes: 15833292},
//                 ]
//             },
//             Case {
//                 test_id: TestId {
//                     name: "position_5".to_string(), 
//                     fen: "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8".to_string()
//                 },
//                 parameters: vec![
//                     Parameter {depth: 5, nodes: 89941194},
//                 ]
//             }
//         ];

//         for case in &cases {
//             let name = &case.test_id.name;
//             let fen = &case.test_id.fen;
//             let mut position = Position::new_with_fen(fen);
            
//             for parameter in &case.parameters {
//                 let expected_nodes = parameter.nodes;
//                 let got_nodes = perft(&mut position, parameter.depth);

//                 assert_eq!(got_nodes, expected_nodes, "Fail at {}, depth {}", name, parameter.depth)
//             }
//         }
//     }

// }