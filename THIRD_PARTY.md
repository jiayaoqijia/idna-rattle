# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `idna`

Copyright (c) 2013-2025 The rust-url developers, under the [MIT](licenses/idna/LICENSE-MIT) or
[Apache-2.0](licenses/idna/LICENSE-APACHE) license, as you choose.

| Files | Follow |
|:--|:--|
| `idna/src/punycode.rt` | The interface of version 1.1.0, in its `src/punycode.rs`: the names and signatures of `encode`, `encode_str`, `decode` and `decode_to_string`, and their documentation |
| `idna/src/uts46.rt` | `verify_dns_length` of its `src/uts46.rs`: the name, the signature, the documentation and the order of the checks |

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it with what it depends on. No copy of it is
in this repository. The code of the encoder and the decoder is new, and follows the RFC.

## Punycode elsewhere in Rattle

The [README](README.md) names two other projects that have it. Nothing here comes from them.

## The definitions

`idna/specs/Punycode.antt` follows [RFC 3492](https://www.rfc-editor.org/rfc/rfc3492), by A. Costello, Copyright (C)
The Internet Society (2003). It takes the names of the RFC's variables and the structure of its pseudocode, and copies
no text beside short phrases that it cites. The sample strings in `idna/specs/Examples.antt` and in the tests are those
of the RFC's section 7.1.

`idna/specs/Uts46.antt` cites two sentences of [UTS #46](https://www.unicode.org/reports/tr46/), Unicode IDNA
Compatibility Processing, © Unicode, Inc. No Unicode data file is in this repository, and none is needed for what it
has.

## The random numbers of the tests

`tests/oracle/src/main.rs` has SplitMix64, by Sebastiano Vigna, which is in the public domain.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the Apache License 2.0. They aren't
part of this repository, but a program that you build contains parts of them.
