# bendian-cli

A small Rust command-line tool for flipping integer hex values between big-endian and little-endian byte order. I wrote it while practising hex parsing, fixed-width formatting, and Rust's standard library only.

## What it does

- Reads a `0x`-prefixed hex integer.
- Infers the byte width from the number of hex digits.
- Requires an even number of digits, so each byte is explicit.
- Supports 1 to 16 bytes.
- `--to le` swaps the bytes into little-endian order.
- `--to be` keeps the input bytes in big-endian order.
- Prints the result with the same byte width, including leading zeroes.

## Usage

```sh
cargo run -- 0x12345678 --to le
# 0x78563412

cargo run -- 0x00000e10 --to le
# 0x100e0000
```

DNS examples are useful here: a TTL like `0x00000e10` is 3600, but the byte layout changes when you look at it little-endian.

## Edge cases

- Odd digit counts are rejected because a half byte is ambiguous.
- Underscores are allowed inside the hex digits.
- Inputs larger than 16 bytes are rejected.
- A missing `--to` value exits with status 2 and prints usage.
- The tool does not guess endianness from context; the input is treated as big-endian text.

## Tests

```sh
cargo test
```

The unit tests live inline in the source modules. They cover parsing, byte swapping, width formatting, and CLI errors.
