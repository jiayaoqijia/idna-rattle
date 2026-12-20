# Security

**Don't use this in production.** It is a research project, nobody has audited it, and only the newest commit on `main`
gets fixes.

## Report a bug

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/idna-rattle/security/advisories/new),
and not in a public issue. Say which commit you used, and give the input or the code that shows the bug.

These count as security bugs:

- Undefined behaviour in a program that Rattle has verified, such as a read outside an array.
- A result that breaks a function's contract.
- A contract that is proved but says the wrong thing or too little, or a proof that rests on an axiom.

These are known, so they need no report: the proofs say nothing about time, memory use or timing attacks, and a
program can end because it has no stack or heap left.

Bugs in the compiler, the proof checker or the standard library belong to
[Rattle](https://github.com/anthropics/rattle).

## What a caller has to know

- `punycode::decode` reads any text that RFC 3492 allows. That includes texts that stand for ASCII alone, such as
  `example-`, and texts that no encoder writes. A program that handles domain names has to refuse those labels itself:
  [RUSTSEC-2024-0421](https://rustsec.org/advisories/RUSTSEC-2024-0421.html) is about versions of the Rust crate up to
  0.5.0 whose processing of names didn't. That processing (UTS #46) is [not in this library](README.md#what-is-missing).
- A text of `n` bytes can make `decode` work for a time that grows with the square of `n`, as in the Rust crate, since
  each code point is inserted into a vector. Limit the length of what you decode.
