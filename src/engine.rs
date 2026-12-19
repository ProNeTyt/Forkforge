//! Search engine for selecting moves.
//!
//! The engine uses a negamax search with alpha-beta pruning and a material
//! evaluation function. It is kept separate from rules and position storage.

use crate::{Color, Move, PieceKind, Position};

const INFINITY: i32 = 1_000_000;
const MATE_SCORE: i32 = 100_000;

/// Searches for the best legal move for the side to move.
///
/// `depth` counts the number of moves to search after the root move. The
/// function returns `None` for checkmate, stalemate, or positions with no move.
pub fn find_best_move(position: &Position, depth: u32) -> Option<Move> {
    if position.is_checkmate() || position.is_stalemate() {
        return None;
    }

    let mut best_move = None;
    let mut best_score = -INFINITY;
    let alpha = -INFINITY;
    let beta = INFINITY;

    for chess_move in position.legal_moves() {
        let mut next = position.clone();
        next.make_move(chess_move);
        let score = -negamax(
            &next,
            depth.saturating_sub(1),
            -beta,
            -alpha.max(best_score),
        );

        if score > best_score {
            best_score = score;
            best_move = Some(chess_move);
        }
    }

    best_move
}

fn negamax(position: &Position, depth: u32, mut alpha: i32, beta: i32) -> i32 {
    if position.is_checkmate() {
        return -MATE_SCORE - depth as i32;
    }
    if position.is_stalemate() {
        return 0;
    }
    if depth == 0 {
        return perspective_evaluation(position);
    }

    let mut best = -INFINITY;
    for chess_move in position.legal_moves() {
        let mut next = position.clone();
        next.make_move(chess_move);
        let score = -negamax(&next, depth - 1, -beta, -alpha);
        best = best.max(score);
        alpha = alpha.max(best);
        if alpha >= beta {
            break;
        }
    }

    best
}

fn perspective_evaluation(position: &Position) -> i32 {
    let white_score = material_evaluation(position);
    match position.side_to_move {
        Color::White => white_score,
        Color::Black => -white_score,
    }
}

fn material_evaluation(position: &Position) -> i32 {
    let mut score = 0;

    for square in 0..64 {
        let Some(piece) = position.piece_at(square) else {
            continue;
        };
        let value = match piece.kind {
            PieceKind::Pawn => 100,
            PieceKind::Knight => 320,
            PieceKind::Bishop => 330,
            PieceKind::Rook => 500,
            PieceKind::Queen => 900,
            PieceKind::King => 20_000,
        };
        score += if piece.color == Color::White {
            value
        } else {
            -value
        };
    }

    score
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_move_is_legal_in_starting_position() {
        let position = Position::starting();
        let chess_move = find_best_move(&position, 2).expect("starting position has moves");
        assert!(position.legal_moves().contains(&chess_move));
    }
}
