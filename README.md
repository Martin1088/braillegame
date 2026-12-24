# Braille Games

Terminal games for learning braille, made for blind and visually impaired
players. They work with speech and with a braille display: plain lines, no
colours, no redrawing. The game speaks German and English.

So far there is one game, **Read braille**: a cell is shown and you type the
character. The braille is uncontracted.

## Start

You need [Rust](https://rustup.rs) 1.82 or newer. The steps are the same on
macOS and in WSL. In WSL, also install a linker with
`sudo apt install build-essential`.

```
cargo run --release
```

The first start asks for the language, how braille should be written, and the
level. You can change these later under Settings.

## Commands during a game

- `?` or an empty line repeats the question
- `:h` gives a hint
- `:s` skips the question
- `:q` goes back

## Code

`src/main.rs` only starts the game. Everything else is in modules:

- `src/braille/` cells, dot numbers, letter tables
- `src/config/` settings and saving them
- `src/game/` menu, setup, rounds and the games
- `src/terminal/` line input and output
- `src/text/` German and English texts

Settings are saved in `~/.config/braillegame/settings.txt`.

Run the tests with `cargo test`.
