# Forkforge

Custom bot in chess for simulation.

## About

Forkforge is a custom chess bot designed for running simulations — useful for testing strategies, analyzing openings, and modeling game scenarios.

## Rust crate

The project is implemented as a Rust 2024 binary crate. It currently includes:

- a board and piece model;
- standard starting-position FEN;
- pseudo-legal move generation;
- king-safety filtering;
- check and checkmate detection;
- pawn promotion;
- castling and en passant;
- interactive UCI-style square moves (`e2e4`, `e7e8q`);
- perft counting for move-search validation.
- alpha-beta search with material evaluation;
- `best [depth]` and `play [depth]` CLI commands.

## Developer structure

- `src/lib.rs` contains the public chess model and rules API.
- `src/engine.rs` contains move search and position evaluation.
- `src/main.rs` provides the interactive command-line frontend.
- Public APIs use Rustdoc comments for IDE and generated documentation.

Run it with:

```sh
cargo run
```

Run the test suite with:

```sh
cargo test
```

## Windows installer

On 64-bit Windows, install the Rust stable toolchain and NSIS, then run:

```powershell
.\installer\build.ps1
```

The script builds the release executable and creates
`dist\Forkforge-Setup-<version>.exe`. The installer adds a Start Menu shortcut
and registers an uninstaller.

## License

This project is licensed under the GNU Affero General Public License v3.0 (AGPL-3.0). See the [LICENSE](LICENSE) file for details.
