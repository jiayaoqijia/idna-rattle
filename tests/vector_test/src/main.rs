// Copyright 2026 The idna-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Reads the file named on the command line, which tests/oracle wrote, and compares each answer. The first lines of
// tests/oracle say how to read it.

use idna::punycode;

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (usize, usize) {
    let mut i = from;
    let mut value: usize = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as usize;
        i += 1;
    }
    (value, i + 1)
}

// What this library gives for a case.
fn answer(kind: u8, input: &str) -> Option<String> {
    if kind == b'd' {
        let characters = punycode::decode(input)?;
        let mut text = String::new();
        for &c in &characters {
            text.push(c);
        }
        return Some(text);
    }
    if kind == b's' {
        return punycode::decode_to_string(input);
    }
    if kind == b'e' {
        let characters: Vec<char> = input.chars().collect();
        return punycode::encode(&characters);
    }
    punycode::encode_str(input)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let kind = data[from];
        let (input, next) = number(&data, from + 2);
        let (status, next) = number(&data, next);
        let (output, start) = number(&data, next);
        let middle = start + input;
        let end = middle + output;
        let is_same = match std::str::from_utf8(&data[start..middle]) {
            Ok(text) if kind == b'v' || kind == b'V' => {
                idna::uts46::verify_dns_length(text, kind == b'V') == (status == 1)
            }
            Ok(text) => match answer(kind, text) {
                Some(result) => status == 1 && result.as_bytes() == &data[middle..end],
                None => status == 0,
            },
            Err(_) => false,
        };
        if is_same {
            passed += 1;
        } else {
            failed += 1;
            println!("wrong: the case at byte {}", from);
        }
        from = end + 1;
    }
    println!("vector_test: {} passed, {} failed", passed, failed);
    if failed != 0 || passed < 2 {
        std::process::exit(1);
    }
}
