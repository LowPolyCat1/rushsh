# rushsh

A fast command-line hashing utility written in Rust. Compute cryptographic hashes for strings using a variety of algorithms.

## Features

- **Multiple hash algorithms**: 17 different hashing algorithms supported
  - SHA family: SHA224, SHA256, SHA384, SHA512, SHA512/224, SHA512/256
  - SHA-3 family: SHA3-224, SHA3-256, SHA3-384, SHA3-512
  - Keccak family: Keccak224, Keccak256, Keccak384, Keccak512, Keccak256-Full
  - BLAKE3
  - MD5

- **Flexible input**: Hash strings directly from the command line or from file paths
- **Dual-licensed**: MIT OR Apache-2.0

## Installation

Ensure you have Rust installed. Then clone and build the project:

```bash
cargo build --release
```

The binary will be located at `target/release/rushsh`.

## Usage

### Hash a string

```bash
rushsh --function <FUNCTION> --string "your input"
```

Or using short flags:

```bash
rushsh -f <FUNCTION> -s "your input"
```

### Hash a file

```bash
rushsh --function <FUNCTION> --path /path/to/file
```

Or using short flags:

```bash
rushsh -f <FUNCTION> -p /path/to/file
```

### Available hash functions

- `sha256` - SHA-256
- `sha224` - SHA-224
- `sha512` - SHA-512
- `sha384` - SHA-384
- `sha512_256` - SHA-512/256
- `sha512_224` - SHA-512/224
- `sha3_256` - SHA3-256
- `sha3_224` - SHA3-224
- `sha3_384` - SHA3-384
- `sha3_512` - SHA3-512
- `blake3` - BLAKE3
- `md5` - MD5
- `keccak224` - Keccak-224
- `keccak256` - Keccak-256
- `keccak384` - Keccak-384
- `keccak512` - Keccak-512
- `keccak256_full` - Keccak-256 (full padding)

### Examples

```bash
# Hash a simple string with SHA-256
rushsh -f sha256 -s "hello world"
# Output: b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9

# Hash with BLAKE3
rushsh -f blake3 -s "hello world"

# Hash with SHA-512
rushsh -f sha512 -s "test"
```

## Project Structure

- `src/main.rs` - Entry point
- `src/lib.rs` - Library interface and CLI argument definitions
- `src/functions.rs` - `HashFunction` enum and hash trait implementations
- `src/hashing.rs` - Generic hashing implementation
- `src/init.rs` - Application initialization and execution logic

## Building

### Development build

```bash
cargo build
```

### Release build (optimized)

```bash
cargo build --release
```

## Testing

Run the test suite:

```bash
cargo test
```

## Dependencies

- `clap` - Command-line argument parsing
- `sha2` - SHA-2 family hashes
- `sha3` - SHA-3 and Keccak family hashes
- `blake3` - BLAKE3 hashing
- `md-5` - MD5 hashing
- `hex` - Hexadecimal encoding

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your option.
See [LICENSE-APACHE](LICENSE-APACHE) and [LICENSE-MIT](LICENSE-MIT) for details.
