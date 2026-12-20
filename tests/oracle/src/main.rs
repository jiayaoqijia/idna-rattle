// Copyright 2026 The idna-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes cases for the vector test, with the answers of the Rust crate `idna` 1.1.0.
//!
//! A case is a line `KIND INPUT STATUS OUTPUT`, with all numbers in base 10. INPUT and OUTPUT are numbers of bytes:
//! those of the input follow the line, then those of the output, and then a line break. Both are UTF-8. The kinds
//! are:
//!
//! - `d`: `punycode::decode`, where the output is the code points as a text
//! - `s`: `punycode::decode_to_string`
//! - `e`: `punycode::encode`, where the input is the code points as a text
//! - `r`: `punycode::encode_str`
//! - `v` and `V`: `uts46::verify_dns_length`, where a dot at the end is refused (`v`) or allowed (`V`)
//!
//! STATUS is 1 for `Some` and 0 for `None`, and for the length check 1 for `true`. That check has no output.

use idna::punycode;
use idna::uts46::verify_dns_length;
use std::io::Write;

struct Random {
    state: u64,
}

impl Random {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn below(&mut self, end: usize) -> usize {
        (self.next() % end as u64) as usize
    }

    /// A code point of one of several kinds, so that short and long deltas, equal code points and the ends of the
    /// ranges all occur.
    fn character(&mut self, kind: usize) -> char {
        let code = match kind {
            0 => 0x61 + self.below(26) as u32,
            1 => self.below(0x80) as u32,
            2 => 0x80 + self.below(0x180) as u32,
            3 => 0x4e00 + self.below(0x200) as u32,
            4 => 0x1f600 + self.below(0x50) as u32,
            5 => [0x80, 0xd7ff, 0xe000, 0xffff, 0x10000, 0x10ffff, 0x7f, 0x2d][self.below(8)],
            6 => 0x430 + self.below(0x20) as u32,
            _ => self.below(0x110000) as u32,
        };
        char::from_u32(code).unwrap_or('\u{fffd}')
    }

    fn characters(&mut self, len: usize) -> Vec<char> {
        // One, two or all kinds in a text
        let (first, second, mixed) = (self.below(8), self.below(8), self.below(4));
        (0..len)
            .map(|_| match mixed {
                0 => self.character(first),
                1 | 2 => {
                    if self.below(3) == 0 {
                        self.character(second)
                    } else {
                        self.character(first)
                    }
                }
                _ => {
                    let kind = self.below(8);
                    self.character(kind)
                }
            })
            .collect()
    }

    /// Characters that a Punycode text has, and a few that it hasn't.
    fn text(&mut self, len: usize) -> String {
        let odd = self.below(4) == 0;
        (0..len)
            .map(|_| {
                let plain = b"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ---aaaa00";
                if odd && self.below(8) == 0 {
                    let odd = ['.', '_', ' ', '\u{0}', '\u{7f}', '\u{e9}', '\u{4e2d}', '\u{1f600}', '@', '[', '`', '{', '/', ':'];
                    odd[self.below(14)]
                } else {
                    plain[self.below(plain.len())] as char
                }
            })
            .collect()
    }
}

struct Cases {
    out: std::io::BufWriter<std::fs::File>,
}

impl Cases {
    fn case(&mut self, kind: char, input: &[u8], output: Option<String>) {
        let status = output.is_some() as u8;
        let output = output.unwrap_or_default();
        writeln!(self.out, "{kind} {} {status} {}", input.len(), output.len()).unwrap();
        self.out.write_all(input).unwrap();
        self.out.write_all(output.as_bytes()).unwrap();
        self.out.write_all(b"\n").unwrap();
    }

    fn length(&mut self, name: &str) {
        for (kind, allowed) in [('v', false), ('V', true)] {
            let status = verify_dns_length(name, allowed) as u8;
            writeln!(self.out, "{kind} {} {status} 0", name.len()).unwrap();
            self.out.write_all(name.as_bytes()).unwrap();
            self.out.write_all(b"\n").unwrap();
        }
    }

    fn decoding(&mut self, text: &str) {
        self.case('d', text.as_bytes(), punycode::decode(text).map(|it| it.into_iter().collect()));
        self.case('s', text.as_bytes(), punycode::decode_to_string(text));
    }

    /// Encodes, and decodes what that gave: as it is, in upper case, and with one character changed, removed or
    /// added.
    fn encoding(&mut self, characters: &[char], random: &mut Random) {
        let text: String = characters.iter().collect();
        let encoded = punycode::encode(characters);
        self.case('e', text.as_bytes(), encoded.clone());
        self.case('r', text.as_bytes(), punycode::encode_str(&text));
        if let Some(encoded) = encoded {
            if characters.len() <= 3000 {
                // The crate reads what it wrote. For longer inputs it doesn't always: see the README.
                assert!(punycode::decode(&encoded).as_deref() == Some(characters));
            }
            if encoded.len() > 300 {
                if random.below(8) == 0 {
                    self.decoding(&encoded);
                }
                return;
            }
            self.decoding(&encoded);
            self.decoding(&encoded.to_ascii_uppercase());
            if !encoded.is_empty() {
                let mut changed: Vec<char> = encoded.chars().collect();
                let place = random.below(changed.len());
                changed[place] = random.text(1).chars().next().unwrap();
                self.decoding(&changed.iter().collect::<String>());
                changed.remove(place);
                self.decoding(&changed.iter().collect::<String>());
            }
            let place = random.below(encoded.len() + 1);
            let mut longer = encoded.clone();
            longer.insert(place, random.text(1).chars().next().unwrap());
            self.decoding(&longer);
        }
    }
}

fn main() {
    let path = std::env::args().nth(1).expect("the file to write");
    let mut cases = Cases { out: std::io::BufWriter::new(std::fs::File::create(path).unwrap()) };
    let mut random = Random { state: 20261220 };

    // The sample strings of section 7.1 of the RFC, (A) to (S), and what the crate's own tests have besides
    for text in [
        "egbpdaj6bu4bxfgehfvwxn",
        "ihqwcrb4cv8a8dqg056pqjye",
        "ihqwctvzc91f659drss3x8bo0yb",
        "Proprostnemluvesky-uyb24dma41a",
        "4dbcagdahymbxekheh6e0a7fei0b",
        "i1baa7eci9glrd9b2ae1bj0hfcgg6iyaf8o0a1dig0cd",
        "n8jok5ay5dzabd5bym9f0cm5685rrjetr6pdxa",
        "989aomsvi5e83db1d2a355cv1e0vak1dwrv93d5xbh15a0dt30a5jpsd879ccm6fea98c",
        "b1abfaaepdrnnbgefbaDotcwatmq2g4l",
        "PorqunopuedensimplementehablarenEspaol-fmd56a",
        "TisaohkhngthchnitingVit-kjcr8268qyxafd2f1b9g",
        "3B-ww4c5e180e575a65lsy2b",
        "-with-SUPER-MONKEYS-pc58ag80a8qai00g7n9n",
        "Hello-Another-Way--fc4qua05auwb3674vfr0b",
        "2-u9tlzr9756bt3uc0v",
        "MajiKoi5-783gue6qz075azm5e",
        "de-jg4avhby1noc0d",
        "d9juau41awczczp",
        "-> $1.00 <--",
        "",
        "-",
        "--",
        "a-",
        "-a",
        "a",
        "a-b",
        "abc-",
        "xn--",
        "bcher-kva",
        "Bcher-kva",
        "BCHER-KVA",
        "bcher-KVA",
        "99999999",
        "999999999",
        "9999999999999",
        "zzzzzzzz",
        "a-zzzzzzzz",
        "b9999999",
        "0000000000",
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "ls8h",
        "\u{e9}-",
        "a\u{e9}-b",
        "abc-\u{e9}",
        "-\u{e9}",
        "\u{0}-a",
        "a b-kva",
    ] {
        cases.decoding(text);
    }

    // Every text of up to two characters from this set, and of three without the odd ones
    let set = "-aA9zZ0b~\u{e9}";
    for a in set.chars() {
        cases.decoding(&a.to_string());
        for b in set.chars() {
            cases.decoding(&format!("{a}{b}"));
            for c in "-az09".chars() {
                cases.decoding(&format!("{a}{b}{c}"));
            }
        }
    }

    // Every code point alone at the ends of the ranges, and each of a wide sample
    let ends = [0xd7ff, 0xe000, 0xfffd, 0xffff, 0x10000, 0x10ffff];
    for code in (0..0x300).chain((0x300..0x110000).step_by(257)).chain(ends) {
        if let Some(c) = char::from_u32(code) {
            cases.encoding(&[c], &mut random);
            cases.encoding(&['a', c], &mut random);
        }
    }

    for len in 0..=70 {
        for _ in 0..60 {
            let characters = random.characters(len);
            cases.encoding(&characters, &mut random);
        }
    }
    for len in [100, 200, 500, 1000, 3000] {
        for _ in 0..12 {
            let characters = random.characters(len);
            cases.encoding(&characters, &mut random);
        }
    }

    // Overflow in the encoder: many code points, and then a large one
    for count in [3854, 3855, 3856, 3857, 4000, 8000] {
        for last in ['\u{10ffff}', '\u{10fffe}', '\u{ffff}', '\u{e000}'] {
            let mut characters = vec!['a'; count];
            characters.push(last);
            cases.encoding(&characters, &mut random);
            characters.insert(0, '\u{80}');
            cases.encoding(&characters, &mut random);
            characters.push(last);
            cases.encoding(&characters, &mut random);
        }
    }

    // What the encoder accepts and the decoder refuses: the delta fits 32 bits, and the decoder's `i` plus it
    // doesn't. The README says more.
    let near = [(3998, 0x80_u32, 0x80 + 1073741), (3998, 0x80, 0x80 + 1073740), (3854, 0x100, 0x10ffff)];
    for (basic, first, second) in near {
        let mut characters = vec!['a'; basic];
        characters.push(char::from_u32(first).unwrap());
        characters.push(char::from_u32(second).unwrap());
        let text: String = characters.iter().collect();
        let encoded = punycode::encode(&characters);
        cases.case('e', text.as_bytes(), encoded.clone());
        if let Some(encoded) = encoded {
            cases.decoding(&encoded);
        }
    }

    // The length check: every number of labels and length near the limits, with and without the dot at the end
    for name in ["", ".", "..", "a", "a.", "a..", ".a", "a.b", "a..b", "a.b.", "xn--bcher-kva.example", " ", "a b.c"] {
        cases.length(name);
    }
    for first in [0, 1, 2, 62, 63, 64, 65, 200] {
        for second in [0, 1, 62, 63, 64] {
            let two = format!("{}.{}", "a".repeat(first), "b".repeat(second));
            cases.length(&"a".repeat(first));
            cases.length(&format!("{}.", "a".repeat(first)));
            cases.length(&two);
            cases.length(&format!("{two}."));
            cases.length(&format!("{two}.."));
            cases.length(&format!(".{two}"));
        }
    }
    for total in 240..=260 {
        // Labels of 63 bytes, and a last one that brings the name to `total`
        let mut name = String::new();
        while name.len() + 64 < total {
            name.push_str(&"c".repeat(63));
            name.push('.');
        }
        let last = total - name.len();
        name.push_str(&"d".repeat(last));
        cases.length(&name);
        cases.length(&format!("{name}."));
    }
    for _ in 0..20000 {
        let len = random.below(300);
        let dots = [2, 8, 40, 70][random.below(4)];
        let name: String = (0..len).map(|_| if random.below(dots) == 0 { '.' } else { 'k' }).collect();
        cases.length(&name);
    }

    // Texts that nothing encoded
    for len in 0..=40 {
        for _ in 0..150 {
            let text = random.text(len);
            cases.decoding(&text);
        }
    }
    // Long digits: overflow of `i`, of the weight, and of the code point; surrogates
    for len in 1..=14 {
        for digit in ["9", "z", "a", "b", "0", "Z", "8"] {
            let text = digit.repeat(len);
            cases.decoding(&text);
            cases.decoding(&format!("abc-{text}"));
            cases.decoding(&format!("{text}a"));
            cases.decoding(&format!("a{text}"));
        }
    }
    for code in [0xd7ff_u32, 0xd800, 0xdbff, 0xdfff, 0xe000, 0x10ffff, 0x110000, 0x110001, 0x1fffff] {
        // What an encoder that knew no surrogates would write for one code point
        let (mut q, mut k, mut text) = (code - 0x80, 36, String::new());
        loop {
            let t = if k <= 72 { 1 } else if k >= 72 + 26 { 26 } else { k - 72 };
            if q < t {
                break;
            }
            let v = t + (q - t) % (36 - t);
            text.push(if v < 26 { (b'a' + v as u8) as char } else { (b'0' + (v as u8 - 26)) as char });
            q = (q - t) / (36 - t);
            k += 36;
        }
        text.push(if q < 26 { (b'a' + q as u8) as char } else { (b'0' + (q as u8 - 26)) as char });
        cases.decoding(&text);
        cases.decoding(&format!("ab-{text}"));
    }
}
