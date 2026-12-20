// Copyright 2026 The idna-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times Punycode. This file also compiles against the Rust crate `idna`, with which it compares: see README.md.

use idna::punycode;
use std::hint::black_box;
use std::time::Instant;

// A label of `len` code points: lower-case letters, and every `other`th one from a block of `width` code points
// from `first` on.
fn label(len: usize, other: usize, first: u32, width: u32) -> Vec<char> {
    let mut data: Vec<char> = Vec::new();
    let mut state: u64 = 20261220;
    for i in 0..len {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let draw = (state >> 40) as u32;
        if i % other == 0 {
            data.push(char::from_u32(first + draw % width).unwrap_or('x'));
        } else {
            data.push(char::from_u32(0x61 + draw % 26).unwrap_or('x'));
        }
    }
    data
}

// `best` is the time of all rounds together.
fn report(name: &str, what: &str, best: u64, rounds: usize) {
    let tenths = best * 10 / rounds as u64;
    println!("{:<8} {:<24} {:>9}.{} ns", name, what, tenths / 10, tenths % 10);
}

const RUNS: usize = 9;

fn one(what: &str, data: Vec<char>, rounds: usize) {
    let text = match punycode::encode(&data) {
        Some(text) => text,
        None => return,
    };

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(punycode::encode(black_box(&data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("encode", what, best, rounds);

    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        for _ in 0..rounds {
            black_box(punycode::decode(black_box(&text)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    report("decode", what, best, rounds);
}

pub fn all() {
    one("6 letters, 1 Latin", label(6, 6, 0xe0, 0x20), 2000000);
    one("12 letters, 3 Latin", label(12, 4, 0xe0, 0x20), 1000000);
    one("8 Cyrillic", label(8, 1, 0x430, 0x20), 1000000);
    one("8 Han", label(8, 1, 0x4e00, 0x5000), 1000000);
    one("63 Han", label(63, 1, 0x4e00, 0x5000), 100000);
    one("1000 mixed", label(1000, 3, 0x4e00, 0x5000), 500);
}
