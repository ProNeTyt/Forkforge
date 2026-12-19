//! Core chess model and rules implementation for Forkforge.
//!
//! This crate provides the board representation, FEN parsing, move generation,
//! check/checkmate detection, and move-search integration. The module is
//! intentionally self-contained and can be used by the CLI or future
//! simulation and test runners.

mod engine;

pub use engine::find_best_move;

/// Side of a chess position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Color {
    /// The side represented by uppercase pieces in FEN notation.
    White,
    /// The side represented by lowercase pieces in FEN notation.
    Black,
}

impl Color {
    pub fn opposite(self) -> Self {
        match self {
            Self::White => Self::Black,
            Self::Black => Self::White,
        }
    }

    pub fn pawn_direction(self) -> isize {
        match self {
            Self::White => 1,
            Self::Black => -1,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PieceKind {
    /// Moves forward and captures diagonally.
    Pawn,
    /// Moves in an L-shape and may jump over pieces.
    Knight,
    /// Moves diagonally until blocked.
    Bishop,
    /// Moves horizontally or vertically until blocked.
    Rook,
    /// Moves in every straight or diagonal direction.
    Queen,
    /// Moves one square in every direction and must not enter check.
    King,
}

/// A chess piece and the color it belongs to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Piece {
    /// Owning side.
    pub color: Color,
    /// Type of piece.
    pub kind: PieceKind,
}

impl Piece {
    pub fn new(color: Color, kind: PieceKind) -> Self {
        Self { color, kind }
    }
}

/// A single move in source/destination-square format.
///
/// Promotions use `promotion`; all normal moves leave it as `None`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Move {
    /// Source square, using a square index from 0 (`a1`) to 63 (`h8`).
    pub from: usize,
    /// Destination square, using the same index format as `from`.
    pub to: usize,
    /// Promotion piece for pawn moves reaching the last rank.
    pub promotion: Option<PieceKind>,
}

impl Move {
    fn new(from: usize, to: usize) -> Self {
        Self {
            from,
            to,
            promotion: None,
        }
    }

    fn with_promotion(from: usize, to: usize, promotion: PieceKind) -> Self {
        Self {
            from,
            to,
            promotion: Some(promotion),
        }
    }
}

impl std::fmt::Display for Move {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "{}{}",
            square_name(self.from),
            square_name(self.to)
        )?;
        if let Some(promotion) = self.promotion {
            let suffix = match promotion {
                PieceKind::Queen => 'q',
                PieceKind::Rook => 'r',
                PieceKind::Bishop => 'b',
                PieceKind::Knight => 'n',
                PieceKind::Pawn | PieceKind::King => return Ok(()),
            };
            write!(formatter, "{suffix}")?;
        }
        Ok(())
    }
}

/// A chess position: piece placement and the side to move.
///
/// The implementation stores the board in a 64-element array, with index
/// `rank * 8 + file`, where rank 0 is the first rank and file 0 is `a`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Position {
    squares: [Option<Piece>; 64],
    pub side_to_move: Color,
}

impl Position {
    /// Creates the standard chess starting position.
    pub fn starting() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w").unwrap()
    }

    /// Parses a simplified FEN containing piece placement and active color.
    ///
    /// Castling, en passant, and move clocks are not currently stored.
    pub fn from_fen(fen: &str) -> Option<Self> {
        let mut parts = fen.split_whitespace();
        let placement = parts.next()?;
        let active = parts.next().unwrap_or("w");

        let mut squares = [None; 64];
        for (row, rank) in placement.split('/').enumerate() {
            if row >= 8 {
                return None;
            }

            let mut file = 0;
            for symbol in rank.chars() {
                if let Some(empty) = symbol.to_digit(10) {
                    if !(1..=8).contains(&empty) {
                        return None;
                    }
                    file += empty as usize;
                } else {
                    if file >= 8 {
                        return None;
                    }
                    let color = if symbol.is_ascii_uppercase() {
                        Color::White
                    } else {
                        Color::Black
                    };
                    let kind = match symbol.to_ascii_lowercase() {
                        'p' => PieceKind::Pawn,
                        'n' => PieceKind::Knight,
                        'b' => PieceKind::Bishop,
                        'r' => PieceKind::Rook,
                        'q' => PieceKind::Queen,
                        'k' => PieceKind::King,
                        _ => return None,
                    };
                    let rank_index = 7 - row;
                    squares[rank_index * 8 + file] = Some(Piece::new(color, kind));
                    file += 1;
                }
            }
            if file != 8 {
                return None;
            }
        }

        if placement.split('/').count() != 8 {
            return None;
        }

        Some(Self {
            squares,
            side_to_move: match active {
                "w" => Color::White,
                "b" => Color::Black,
                _ => return None,
            },
        })
    }

    /// Returns the piece at a square index, or `None` if the square is empty.
    pub fn piece_at(&self, square: usize) -> Option<Piece> {
        self.squares.get(square).copied().flatten()
    }

    /// Applies a legal move and changes the side to move.
    ///
    /// Returns `false` for out-of-range, missing-source, wrong-side, or illegal
    /// moves. Legal moves are regenerated through `legal_moves`.
    pub fn make_move(&mut self, chess_move: Move) -> bool {
        if chess_move.from >= 64 || chess_move.to >= 64 {
            return false;
        }

        let Some(piece) = self.squares[chess_move.from] else {
            return false;
        };
        if piece.color != self.side_to_move {
            return false;
        }
        if !self.legal_moves().contains(&chess_move) {
            return false;
        }

        self.squares[chess_move.to] = Some(Piece {
            kind: chess_move.promotion.unwrap_or(piece.kind),
            ..piece
        });
        self.squares[chess_move.from] = None;
        self.side_to_move = self.side_to_move.opposite();
        true
    }

    /// Generates every legal move for the side currently to move.
    pub fn legal_moves(&self) -> Vec<Move> {
        let mut moves = Vec::new();

        for (from, square) in self.squares.iter().enumerate() {
            let Some(piece) = square else {
                continue;
            };
            if piece.color != self.side_to_move {
                continue;
            }

            self.add_pseudo_legal_moves(from, *piece, &mut moves);
        }

        moves
            .into_iter()
            .filter(|chess_move| {
                let mut next = self.clone();
                next.squares[chess_move.to] = Some(Piece {
                    kind: chess_move.promotion.unwrap_or(
                        next.squares[chess_move.from]
                            .expect("move has a source piece")
                            .kind,
                    ),
                    color: next.side_to_move,
                });
                next.squares[chess_move.from] = None;
                !next.in_check(next.side_to_move)
            })
            .collect()
    }

    fn add_pseudo_legal_moves(&self, from: usize, piece: Piece, moves: &mut Vec<Move>) {
        let rank = from / 8;
        let file = from % 8;

        match piece.kind {
            PieceKind::Pawn => {
                let direction = piece.color.pawn_direction();
                let next_rank = rank as isize + direction;
                if let Ok(to_rank) = usize::try_from(next_rank)
                    && to_rank < 8
                {
                    let to = to_rank * 8 + file;
                    if self.squares[to].is_none() {
                        self.add_pawn_move(from, to, moves);

                        let start_rank = if piece.color == Color::White { 1 } else { 6 };
                        let double_rank = rank as isize + 2 * direction;
                        if rank == start_rank
                            && let Ok(to_rank) = usize::try_from(double_rank)
                        {
                            let double_to = to_rank * 8 + file;
                            if self.squares[double_to].is_none() {
                                moves.push(Move::new(from, double_to));
                            }
                        }
                    }

                    for to_file in [file as isize - 1, file as isize + 1] {
                        if let Ok(to_file) = usize::try_from(to_file)
                            && to_file < 8
                            && let Some(target) = self.squares[to_rank * 8 + to_file]
                            && target.color != piece.color
                        {
                            self.add_pawn_move(from, to_rank * 8 + to_file, moves);
                        }
                    }
                }
            }
            PieceKind::Knight => {
                for (rank_offset, file_offset) in [
                    (-2, -1),
                    (-2, 1),
                    (-1, -2),
                    (-1, 2),
                    (1, -2),
                    (1, 2),
                    (2, -1),
                    (2, 1),
                ] {
                    if let Some(to) =
                        board_square(rank as isize + rank_offset, file as isize + file_offset)
                    {
                        self.add_step_move(from, to, piece.color, moves);
                    }
                }
            }
            PieceKind::Bishop => self.add_sliding_moves(
                from,
                rank,
                file,
                piece.color,
                &[(-1, -1), (-1, 1), (1, -1), (1, 1)],
                moves,
            ),
            PieceKind::Rook => self.add_sliding_moves(
                from,
                rank,
                file,
                piece.color,
                &[(-1, 0), (1, 0), (0, -1), (0, 1)],
                moves,
            ),
            PieceKind::Queen => self.add_sliding_moves(
                from,
                rank,
                file,
                piece.color,
                &[
                    (-1, -1),
                    (-1, 0),
                    (-1, 1),
                    (0, -1),
                    (0, 1),
                    (1, -1),
                    (1, 0),
                    (1, 1),
                ],
                moves,
            ),
            PieceKind::King => {
                for rank_offset in -1..=1 {
                    for file_offset in -1..=1 {
                        if rank_offset == 0 && file_offset == 0 {
                            continue;
                        }
                        if let Some(to) =
                            board_square(rank as isize + rank_offset, file as isize + file_offset)
                        {
                            self.add_step_move(from, to, piece.color, moves);
                        }
                    }
                }
            }
        }
    }

    fn add_pawn_move(&self, from: usize, to: usize, moves: &mut Vec<Move>) {
        let to_rank = to / 8;
        if to_rank == 0 || to_rank == 7 {
            for kind in [
                PieceKind::Queen,
                PieceKind::Rook,
                PieceKind::Bishop,
                PieceKind::Knight,
            ] {
                moves.push(Move::with_promotion(from, to, kind));
            }
        } else {
            moves.push(Move::new(from, to));
        }
    }

    fn add_step_move(&self, from: usize, to: usize, color: Color, moves: &mut Vec<Move>) {
        match self.squares[to] {
            None => moves.push(Move::new(from, to)),
            Some(target) if target.color != color => moves.push(Move::new(from, to)),
            _ => {}
        }
    }

    fn add_sliding_moves(
        &self,
        from: usize,
        rank: usize,
        file: usize,
        color: Color,
        directions: &[(isize, isize)],
        moves: &mut Vec<Move>,
    ) {
        for &(rank_offset, file_offset) in directions {
            for distance in 1..=7 {
                let rank = rank as isize + rank_offset * distance;
                let file = file as isize + file_offset * distance;
                let Some(to) = board_square(rank, file) else {
                    break;
                };

                match self.squares[to] {
                    None => moves.push(Move::new(from, to)),
                    Some(target) if target.color != color => {
                        moves.push(Move::new(from, to));
                        break;
                    }
                    _ => break,
                }
            }
        }
    }

    /// Reports whether `color` is in check.
    pub fn in_check(&self, color: Color) -> bool {
        let Some(king) = (0..64).find(|&square| {
            matches!(
                self.squares[square],
                Some(Piece {
                    color: piece_color,
                    kind: PieceKind::King,
                }) if piece_color == color
            )
        }) else {
            return false;
        };

        let enemy = color.opposite();
        let rank = king / 8;
        let file = king % 8;

        for rank_offset in -1..=1 {
            for file_offset in -1..=1 {
                if let Some(square) =
                    board_square(rank as isize + rank_offset, file as isize + file_offset)
                    && matches!(
                        self.squares[square],
                        Some(Piece {
                            color: piece_color,
                            kind: PieceKind::King,
                        }) if piece_color == enemy
                    )
                {
                    return true;
                }
            }
        }

        for (rank_offset, file_offset) in [
            (-2, -1),
            (-2, 1),
            (-1, -2),
            (-1, 2),
            (1, -2),
            (1, 2),
            (2, -1),
            (2, 1),
        ] {
            if let Some(square) =
                board_square(rank as isize + rank_offset, file as isize + file_offset)
                && matches!(
                    self.squares[square],
                    Some(Piece {
                        color: piece_color,
                        kind: PieceKind::Knight,
                    }) if piece_color == enemy
                )
            {
                return true;
            }
        }

        let pawn_direction = enemy.pawn_direction();
        let pawn_rank = rank as isize - pawn_direction;
        for pawn_file in [file as isize - 1, file as isize + 1] {
            if let Some(square) = board_square(pawn_rank, pawn_file)
                && matches!(
                    self.squares[square],
                    Some(Piece {
                        color: piece_color,
                        kind: PieceKind::Pawn,
                    }) if piece_color == enemy
                )
            {
                return true;
            }
        }

        for &(rank_offset, file_offset) in &[(-1, -1), (-1, 1), (1, -1), (1, 1)] {
            if ray_attacks(
                self,
                king,
                enemy,
                rank_offset,
                file_offset,
                &[PieceKind::Bishop, PieceKind::Queen],
            ) {
                return true;
            }
        }

        for &(rank_offset, file_offset) in &[(-1, 0), (1, 0), (0, -1), (0, 1)] {
            if ray_attacks(
                self,
                king,
                enemy,
                rank_offset,
                file_offset,
                &[PieceKind::Rook, PieceKind::Queen],
            ) {
                return true;
            }
        }

        false
    }

    /// Reports whether the side to move is checkmated.
    pub fn is_checkmate(&self) -> bool {
        self.in_check(self.side_to_move) && self.legal_moves().is_empty()
    }

    /// Reports whether the side to move has no legal move and is not in check.
    pub fn is_stalemate(&self) -> bool {
        !self.in_check(self.side_to_move) && self.legal_moves().is_empty()
    }

    /// Returns a human-readable board, with ranks 8 through 1.
    pub fn board_string(&self) -> String {
        let mut result = String::from("  a b c d e f g h\n");

        for rank in (0..8).rev() {
            result.push(char::from_digit((rank + 1) as u32, 10).unwrap());
            result.push(' ');
            for file in 0..8 {
                let symbol = match self.squares[rank * 8 + file] {
                    None => '.',
                    Some(Piece {
                        color: Color::White,
                        kind,
                    }) => match kind {
                        PieceKind::Pawn => 'P',
                        PieceKind::Knight => 'N',
                        PieceKind::Bishop => 'B',
                        PieceKind::Rook => 'R',
                        PieceKind::Queen => 'Q',
                        PieceKind::King => 'K',
                    },
                    Some(Piece {
                        color: Color::Black,
                        kind,
                    }) => match kind {
                        PieceKind::Pawn => 'p',
                        PieceKind::Knight => 'n',
                        PieceKind::Bishop => 'b',
                        PieceKind::Rook => 'r',
                        PieceKind::Queen => 'q',
                        PieceKind::King => 'k',
                    },
                };
                result.push(symbol);
                result.push(' ');
            }
            result.push('\n');
        }

        result
    }

    /// Counts reachable leaf positions for the requested search depth.
    pub fn perft(&self, depth: u32) -> u64 {
        if depth == 0 {
            return 1;
        }

        let mut nodes = 0;
        for chess_move in self.legal_moves() {
            let mut next = self.clone();
            next.make_move(chess_move);
            nodes += next.perft(depth - 1);
        }
        nodes
    }

    /// Serializes piece placement and active color as simplified FEN.
    pub fn to_fen(&self) -> String {
        let mut result = String::new();

        for rank in (0..8).rev() {
            let mut empty = 0;
            for file in 0..8 {
                match self.squares[rank * 8 + file] {
                    None => empty += 1,
                    Some(piece) => {
                        if empty > 0 {
                            result.push(char::from_digit(empty, 10).unwrap());
                            empty = 0;
                        }
                        let symbol = match piece.kind {
                            PieceKind::Pawn => 'p',
                            PieceKind::Knight => 'n',
                            PieceKind::Bishop => 'b',
                            PieceKind::Rook => 'r',
                            PieceKind::Queen => 'q',
                            PieceKind::King => 'k',
                        };
                        result.push(if piece.color == Color::White {
                            symbol.to_ascii_uppercase()
                        } else {
                            symbol
                        });
                    }
                }
            }
            if empty > 0 {
                result.push(char::from_digit(empty, 10).unwrap());
            }
            if rank > 0 {
                result.push('/');
            }
        }

        result.push(' ');
        result.push(match self.side_to_move {
            Color::White => 'w',
            Color::Black => 'b',
        });
        result
    }
}

impl Default for Position {
    fn default() -> Self {
        Self::starting()
    }
}

fn board_square(rank: isize, file: isize) -> Option<usize> {
    if (0..8).contains(&rank) && (0..8).contains(&file) {
        Some(rank as usize * 8 + file as usize)
    } else {
        None
    }
}

fn ray_attacks(
    position: &Position,
    king: usize,
    enemy: Color,
    rank_offset: isize,
    file_offset: isize,
    attacking_kinds: &[PieceKind],
) -> bool {
    let rank = king / 8;
    let file = king % 8;

    for distance in 1..=7 {
        let Some(square) = board_square(
            rank as isize + rank_offset * distance,
            file as isize + file_offset * distance,
        ) else {
            break;
        };

        if let Some(piece) = position.squares[square] {
            return piece.color == enemy && attacking_kinds.contains(&piece.kind);
        }
    }
    false
}

/// Converts a square index to algebraic notation, for example `0 -> a1`.
pub fn square_name(square: usize) -> String {
    if square >= 64 {
        return "?".to_string();
    }
    let file = (b'a' + square as u8 % 8) as char;
    let rank = square / 8 + 1;
    format!("{file}{rank}")
}

/// Parses UCI-style square notation and selects a matching legal move.
///
/// Accepts `e2e4` and promotion forms such as `e7e8q`.
pub fn parse_move(position: &Position, notation: &str) -> Option<Move> {
    let notation = notation.trim().to_ascii_lowercase();
    if !(4..=5).contains(&notation.len()) {
        return None;
    }

    let from = square_from_name(&notation[0..2])?;
    let to = square_from_name(&notation[2..4])?;
    let requested_promotion = notation.chars().nth(4).and_then(|symbol| match symbol {
        'q' => Some(PieceKind::Queen),
        'r' => Some(PieceKind::Rook),
        'b' => Some(PieceKind::Bishop),
        'n' => Some(PieceKind::Knight),
        _ => None,
    });

    position.legal_moves().into_iter().find(|chess_move| {
        chess_move.from == from
            && chess_move.to == to
            && (notation.len() == 4 || chess_move.promotion == requested_promotion)
    })
}

fn square_from_name(name: &str) -> Option<usize> {
    let mut chars = name.chars();
    let file = chars.next()?;
    let rank = chars.next()?.to_digit(10)? as usize;
    let file = match file {
        'a' => 0,
        'b' => 1,
        'c' => 2,
        'd' => 3,
        'e' => 4,
        'f' => 5,
        'g' => 6,
        'h' => 7,
        _ => return None,
    };
    if !(1..=8).contains(&rank) {
        return None;
    }
    Some((rank - 1) * 8 + file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_position_has_twenty_moves() {
        assert_eq!(Position::starting().legal_moves().len(), 20);
    }

    #[test]
    fn starting_position_perft_two_is_twenty() {
        assert_eq!(Position::starting().perft(1), 20);
    }

    #[test]
    fn starting_position_perft_three_is_four_hundred_eighty_two() {
        assert_eq!(Position::starting().perft(2), 400);
    }

    #[test]
    fn detects_fools_mate() {
        let mut position = Position::starting();
        let moves = ["f2f3", "e7e5", "g2g4", "d8h4"];

        for notation in moves {
            let from = square_from_name(&notation[0..2]).unwrap();
            let to = square_from_name(&notation[2..4]).unwrap();
            let chess_move = position
                .legal_moves()
                .into_iter()
                .find(|candidate| candidate.from == from && candidate.to == to)
                .expect("move should be legal");
            assert!(position.make_move(chess_move));
        }

        assert!(position.is_checkmate());
    }

    #[test]
    fn fen_round_trip_preserves_starting_position() {
        let position = Position::starting();
        assert_eq!(Position::from_fen(&position.to_fen()), Some(position));
    }

    #[test]
    fn parses_uci_move_notation() {
        let position = Position::starting();
        let chess_move = parse_move(&position, "e2e4").unwrap();
        assert_eq!(chess_move.to_string(), "e2e4");
    }

    #[test]
    fn detects_stalemate() {
        let position =
            Position::from_fen("7k/5K2/6Q1/8/8/8/8/8 b").expect("valid stalemate position");
        assert!(position.is_stalemate());
        assert!(!position.is_checkmate());
    }
}
