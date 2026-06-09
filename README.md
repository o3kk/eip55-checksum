# eip55-checksum

Small Rust CLI for EIP-55 checksum casing. It takes an Ethereum hex address and returns the mixed-case form defined by EIP-55. No network calls, no dependencies.

## Quick start

```sh
cargo run -- checksum 0xfb6916095ca1df60bb79ce92ce3ea74c37c5d359
```

Output:

```text
0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

Verify an address:

```sh
cargo run -- verify 0xfB6916095ca1df60bB79Ce92cE3Ea74c37c5d359
```

```text
valid
```

Exit codes: 0 for success, 1 for an invalid checksum, 2 for bad input or usage.

## How it works

The input is normalised to 40 lowercase hex characters, then hashed with Keccak-256. Each alphabetic hex digit is uppercased when the matching hash nibble is 8 or higher. Digits are unchanged.

The checksum step does not validate the address itself. It only applies and checks EIP-55 casing.

## Commands

| Command | Result |
| --- | --- |
| checksum <address> | Print the EIP-55 form |
| verify <address> | Print valid or invalid |

Addresses may include 0x or 0X. The prefix is optional. Input must be exactly 40 hex characters after the prefix.

## Examples

```sh
cargo run -- checksum 0x5aaeb6053f3e94c9b9a09f33669435e7ef1beaed
cargo run -- checksum 0x8617e340b3d01fa5f11f306f4090fd50e238070d
```

```text
0x5aAeb6053F3E94C9b9A09f33669435E7Ef1BeAed
0x8617E340B3D01FA5F11F306F4090FD50E238070D
```

## Project layout

src/keccak.rs - Keccak-256 sponge over a 1600-bit state
src/checksum.rs - parsing, casing, and unit tests
src/main.rs - command line entry point

## Development

```sh
cargo test
cargo clippy -- -D warnings
```

The crate uses only the Rust standard library. It builds with stable Rust and has an empty [dependencies] section.

## Limits

This is a formatting utility. It does not check EIP-55 for all-lowercase or all-uppercase input as checksummed; verify reports valid only when the input casing matches the computed form.

License: MIT.
