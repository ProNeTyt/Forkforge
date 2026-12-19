//! Command-line interface for Forkforge chess simulations.

use forkforge::{Position, find_best_move, parse_move};
use std::io::{self, Write};

fn main() {
    let mut position = Position::starting();
    println!("Forkforge: chess simulation bot");
    println!(
        "Enter moves as e2e4, or type 'fen', 'moves', 'best [depth]', 'play [depth]', 'new', or 'quit'."
    );

    loop {
        print!("\n{}", position.board_string());
        println!(
            "{} to move. {}",
            match position.side_to_move {
                forkforge::Color::White => "White",
                forkforge::Color::Black => "Black",
            },
            if position.in_check(position.side_to_move) {
                "Check."
            } else {
                "No check."
            }
        );

        print!("forkforge> ");
        let _ = io::stdout().flush();
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_err() {
            break;
        }

        match input.trim().to_ascii_lowercase().as_str() {
            "quit" | "exit" => break,
            "new" => position = Position::starting(),
            "fen" => println!("{}", position.to_fen()),
            "moves" => println!(
                "{}",
                position
                    .legal_moves()
                    .iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(" ")
            ),
            "" => continue,
            command if command.starts_with("best") => {
                let depth = parse_depth(command, 3);
                match find_best_move(&position, depth) {
                    Some(chess_move) => println!("Best move at depth {depth}: {chess_move}"),
                    None => println!("No move: game has ended."),
                }
            }
            command if command.starts_with("play") => {
                let depth = parse_depth(command, 3);
                match find_best_move(&position, depth) {
                    Some(chess_move) => {
                        if position.make_move(chess_move) {
                            println!("Bot played {chess_move}");
                            if position.is_checkmate() {
                                println!("Checkmate.");
                            } else if position.is_stalemate() {
                                println!("Stalemate.");
                            }
                        }
                    }
                    None => println!("No move: game has ended."),
                }
            }
            notation => match parse_move(&position, notation) {
                Some(chess_move) => {
                    if position.make_move(chess_move) {
                        println!("Played {chess_move}");
                        if position.is_checkmate() {
                            println!("Checkmate.");
                        } else if position.is_stalemate() {
                            println!("Stalemate.");
                        }
                    }
                }
                None => println!("Illegal or unrecognized move."),
            },
        }
    }
}

fn parse_depth(command: &str, default: u32) -> u32 {
    command
        .split_whitespace()
        .nth(1)
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}
