---
name: idna-rattle
description: "Use idna-rattle, proved Punycode (RFC 3492) for Rattle with the names of the Rust crate `idna`. Use when Rattle code (.rt files) encodes or decodes Punycode labels, checks the length of a DNS name, when porting Rust code that uses `idna::punycode`, or when a proof has to say what a Punycode text stands for. It has no `domain_to_ascii`."
license: GPL-3.0-only
---

# idna-rattle

Punycode as in RFC 3492, and the length check of UTS #46. The contracts are proved, so your own proofs can build on
them. **It doesn't process domain names**: there is no `domain_to_ascii`, `domain_to_unicode` or `Uts46`, so no
mapping, no normalization and no check of what a label may contain. Tell the user so if their task needs that.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `idna-rattle`, and ask the user where it is if you find none.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "idna_rattle")
   local_path_override(module_name = "idna_rattle", path = "../idna-rattle")
   ```

3. Add `"@idna_rattle//idna"` to the `deps` of the target in `BUILD.bazel`, beside `"@rattle//library/std"`.

[`example`](../../example) is a whole program with a contract and its proof. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use idna::punycode;

let text = punycode::encode_str("bücher");                 // Some("bcher-kva")
let back = punycode::decode_to_string("bcher-kva");        // Some("bücher")

let characters: Vec<char> = "bücher".chars().collect();
let same = punycode::encode(&characters);                  // Option<String>
let points = punycode::decode("bcher-kva");                // Option<Vec<char>>

let fits = idna::uts46::verify_dns_length("xn--bcher-kva.example", false);   // true
```

- **A label has no `xn--` here.** Take the prefix away before `decode`, and put it in front after `encode`.
- **One label at a time.** A dot is not a digit, so `decode` of a whole name is `None`.
- **`None` from `decode`** means a character that is no digit, a basic part that isn't ASCII, an integer that doesn't
  end, a number that is no Unicode scalar value, or an overflow of 32 bits.
- **`None` from `encode`** means an overflow of 32 bits, which takes thousands of code points.
- **`decode` keeps the case** of the letters before the last hyphen, and reads digits in both cases.
- **`decode` accepts texts that stand for ASCII alone**, such as `example-`. A program that compares host names has to
  refuse such labels itself.
- **`verify_dns_length`** takes the ASCII form of a name. Its second argument says whether a dot at the end is allowed.
- **Limit the length** of what you decode: the time can grow with its square.

## Prove with it

`Rattle.idna.specs.Punycode` has the definitions, on lists of numbers: a text is the list of its bytes, and code
points are a list of numbers.

| Word | Meaning |
|:--|:--|
| `encode points` | `Some` of the text, or `None` |
| `encode_str text` | The same for the code points of a text, `encode (characters_of text)` |
| `decode text` | `Some` of the code points, or `None` |
| `decode_to_string text` | The same, as UTF-8 |
| `adapt`, `threshold`, `integer`, `run`, `pass`, `rounds` | The parts of the RFC, if you have to look inside |

`Rattle.idna.specs.Uts46` has `verify_dns_length name allowed`, `fits` and `labels_fit`.

| After | The fact is |
|:--|:--|
| `punycode::encode(input)` | `known.encode.ensures.value : result ≡ encode input.now` |
| `punycode::encode_str(text)` | `known.encode_str.ensures.value : result ≡ encode_str text.now` |
| `punycode::decode(text)` | `known.decode.ensures.value : result ≡ decode text.now` |
| `punycode::decode_to_string(text)` | `known.decode_to_string.ensures.value : result ≡ decode_to_string text.now` |
| `uts46::verify_dns_length(name, allowed)` | `known.verify_dns_length.ensures.value : result ≡ verify_dns_length name.now allowed` |

Inside the arm of a `match`, the fact of a call is `way.decode.ensures.value`, as in the example.

`Rattle.idna.specs.Roundtrip` has the law for callers:

| Lemma | Says |
|:--|:--|
| `encode-decodes input text back encoded decoded` | `back ≡ input`, from `encoded : encode input ≡ Some text` and `decoded : decode text ≡ Some back` |

It doesn't say that `decode` succeeds. That is false for some inputs of thousands of code points, so a contract of
yours has to allow `None`, as the one in [`example/src/main.rt`](../../example/src/main.rt) does.
[`example/proofs/Lib.antt`](../../example/proofs/Lib.antt) shows how to carry the two equations to the lemma after a
`match`, and how to get from a `String` to its `&str` with `as_str`.

The definitions are shut. To compute with one in a proof, name it on an `unfolding` line, as
`idna/specs/Examples.antt` does for whole texts.

## Check your work

- `bazel run //PACKAGE:NAME.dev` lists open goals in seconds to minutes, but gives no verdict. Only `bazel build` with
  exit status 0 does.
- The first build also checks Rattle's standard library, which takes about half an hour on 8 cores.
- If a goal stays open, strengthen an invariant or add a lemma. Don't weaken a contract, and don't use `unproved`,
  `proved = False` or an axiom, because then the proof says nothing.
- Rattle's own `rattle` and `antt` skills explain contracts, invariants and tactics.

## License

The library is under GPL-3.0. Tell the user if their project isn't under a compatible license, because a program that
contains the library can then not be distributed.
