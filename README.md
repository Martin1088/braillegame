# Braille Games

Terminal games for learning braille, made for blind and visually impaired
players. They work with speech and with a braille display: plain lines, no
colours, no redrawing. The game speaks German and English.

## Games

- **Read braille:** a cell is shown and you type the character.
- **Write braille:** a character is given and you type its dots.
- **Letter Chasing:** type each announced letter as fast as you can.
- **Quiz:** numbers, words and animals, in turn to read and to write.

A round has 10 questions. The braille is uncontracted (in German:
Basisschrift).

### Typing dots

Type dot numbers like `124` or `1-2-4`, or use the keys `f d s` for dots
1 2 3 and `j k l` for dots 4 5 6. Type the keys one after another, not
together. Put a space between cells: `bad` is `12 1 145`. Numbers start with
the number sign: `5` is `3456 15`.

## Start

Download the game for your computer from the
[releases page](https://github.com/Martin1088/braillegame/releases):

- Linux and WSL, Intel or AMD: `braillegame-linux-x86_64.tar.gz`
- macOS, Apple Silicon: `braillegame-macos-arm64.tar.gz`

Then unpack and start it in the terminal, here for Linux and WSL:

```
tar -xzf braillegame-linux-x86_64.tar.gz
cd braillegame-linux-x86_64
./braillegame
```

The macOS download is not signed by Apple. If macOS refuses to open it, run
this once in the unpacked folder:

```
xattr -d com.apple.quarantine braillegame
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
- `src/text/` German and English texts, spelling alphabets and quiz words

Settings are saved in `~/.config/braillegame/settings.txt`.

## Development

You need [Rust](https://rustup.rs) 1.82 or newer and
[just](https://just.systems). In WSL, also install a linker with
`sudo apt install build-essential`.

- `just run` starts the game
- `just check` checks format, lints and tests
- `just package` builds the download for this computer
- `just` lists all commands

Changes go to `develop`. See [docs/releasing.md](docs/releasing.md) for
releases.
