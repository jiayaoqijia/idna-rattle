<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">idna-rattle</h1>

<p align="center">
  <strong>Punycode, proved against RFC 3492</strong>
  <br />
  The Punycode of the Rust crate <a href="https://github.com/servo/rust-url/tree/main/idna"><code>idna</code></a>, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/unsafe-1%20call%2C%20proved-brightgreen" alt="unsafe: 1 call, proved" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20idna%201.1.0-228%2C717%20cases-blue" alt="tested against idna 1.1.0: 228,717 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/servo/rust-url/tree/main/idna"><img src="https://img.shields.io/badge/port%20of-idna%20(Punycode)-dea584?logo=rust&amp;logoColor=white" alt="port of: idna (Punycode)" /></a>
  <img src="https://img.shields.io/badge/platform-x86--64%20Linux-555555?logo=linux&amp;logoColor=white" alt="platform: x86-64 Linux" />
  <a href="#use-it-with-an-ai-model"><img src="https://img.shields.io/badge/AI%20skill-included-d97757?logo=claude&amp;logoColor=white" alt="AI skill: included" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-a42e2b?logo=gnu&amp;logoColor=white" alt="license: GPL-3.0" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> &middot;
  <a href="#formal-verification">Formal verification</a> &middot;
  <a href="#what-it-took">What it took</a> &middot;
  <a href="#design">Design</a> &middot;
  <a href="#api">API</a> &middot;
  <a href="#tests">Tests</a> &middot;
  <a href="#benchmarks">Benchmarks</a> &middot;
  <a href="#use-it-with-an-ai-model">AI skill</a> &middot;
  <a href="#faq">FAQ</a>
</p>

---

> [!WARNING]
> **This is a research project, and it isn't ready for production.** Rattle is itself a research preview, and
> nobody has audited this code for security. The interface may change without notice.

> [!IMPORTANT]
> **This is a part of `idna`, not all of it.** It has the module `punycode` and the length check of `uts46`. The
> processing of whole domain names (`domain_to_ascii`, `domain_to_unicode`, `Uts46`) [is missing](#what-is-missing).
> `punycode` takes texts of any length, and its time grows with the square of it, so limit the length of a text from a
> stranger.

A domain name such as `bücher.example` travels through the DNS as `xn--bcher-kva.example`. The part after `xn--` is
Punycode: the ASCII letters of the label, a hyphen, and then numbers that say where each other code point goes. The
numbers are written with digits whose weights change as the text goes on, and RFC 3492 says that an implementation has
to fail where its integers would overflow. This library has that encoding with the names of the Rust crate. It is proved
that each function gives exactly what a definition written from the RFC gives, with every failure.

```rust
use idna::punycode;

assert!(punycode::encode_str("bücher") == Some(String::from("bcher-kva")));
assert!(punycode::decode_to_string("bcher-kva") == Some(String::from("bücher")));

assert!(punycode::decode("bcher-kv!").is_none());      // not a digit
assert!(punycode::decode("99999999").is_none());       // too large for 32 bits
```

| Claim | Basis |
|:--|:--|
| `encode`, `encode_str`, `decode` and `decode_to_string` give exactly what the definition gives, with `None` exactly where it says so. Nothing panics, every call ends, and nothing reads or writes memory that it shouldn't | **Proved**, for every input |
| Whatever `decode` reads from a text that `encode` wrote is the code points that were encoded | **Proved**, for every input |
| The definition is that of RFC 3492 | **Read** against the RFC, and the proof checker computes four of the RFC's samples from it |
| It gives the same results as the Rust crate 1.1.0, in 228,717 cases | **Tested** |
| Decoding a label takes 0.6 to 0.9 times as long as in the Rust crate, and encoding 0.97 to 1.17 times | **Measured**, on one machine |

**Related work.** Others have Punycode in Rattle too. Neither was built or reviewed here, and the notes say what their
sources show:

- [apenugon/rattle-seeds](https://github.com/apenugon/rattle-seeds/tree/a181aa7a3a3743d2ee7c4b54810d9c0497c01f59/punycode)
  has an encoder and a decoder with an interface of its own, over `u32` code points and bytes. Their contracts say that
  the results are those of its own definition of the RFC, for inputs of up to 1,024 code points or bytes.
- [gersh/hognose](https://github.com/gersh/hognose/blob/a7839d4131b99635c4dd736b0411962bfcb9c4b7/web/src/idna.rt) has
  the whole way from a domain name to ASCII for a browser, with mapping, NFC, the Bidi and joiner rules and Punycode.
  Its contracts are about bounds, and it is proved to be safe for memory.

This one has the names and the results of the Rust crate for inputs of every length, the law that decoding returns what
was encoded, and tests against the crate. It has less of IDNA than the second.

## Features

- **Proved from a definition of the RFC**, for texts of every length.
- **Every failure is in the contract**: a character that is no digit, a number that doesn't end, a code point that is
  none, and each of the places where the RFC says "fail on overflow".
- **A law for callers**: what is decoded from an encoded text is what was encoded.
- **The names of the Rust crate** for Punycode, so a program can move from one to the other.
- **The length check for DNS**, `uts46::verify_dns_length`, proved against the sentence of UTS #46.

## Quickstart

You need x86-64 Linux, gcc, Python 3 and [Bazelisk](https://bazel.build/install/bazelisk), installed as `bazel`. Rattle
has no package manager and no binary release, so build its compiler from source first. That takes four to six hours,
needs [rustup](https://rustup.rs) and 32 GiB of memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)
```

Then get this repository beside it, check every proof, and run the tests:

```bash
git clone https://github.com/jiayaoqijia/idna-rattle.git
cd idna-rattle
bazel build //...
bazel run //example

# Write the test cases with the Rust crate, and replay them with the proved program
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/idna.txt)
bazel run //tests/vector_test -- $PWD/tests/vectors/idna.txt
```

The first build also checks the proofs of Rattle's standard library, which took about half an hour on 8 cores. This
library's own proofs take about a minute more. The last command ends with a line `vector_test: N passed, 0 failed`.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "idna_rattle")
local_path_override(module_name = "idna_rattle", path = "../idna-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@idna_rattle//idna",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The contracts rest on
[`idna/specs/Punycode.antt`](idna/specs/Punycode.antt), which is written from sections 5 and 6 of
[RFC 3492](https://www.rfc-editor.org/rfc/rfc3492) and not from the code. A text is the list of its bytes, a code point
is a number, and `maxint` is 2³² − 1. These are its main parts, a little shortened. A `…` before the arguments stands
for a number that bounds the recursion, which the proof checker asks for. The code has loops without such a bound and
is proved to give the same, so the bound never cuts a result short:

```
threshold k bias = cond (leb k bias) 1 (cond (leb (bias + 26) k) 26 (k - bias))      -- t, in 6.2 and 6.3

adapt delta points is_first =                                                         -- 6.1
    let damped = delta / cond is_first 700 2 in
    adapt_loop … (damped + damped / points) 0
adapt_loop … delta k = cond (ltb 455 delta) (adapt_loop … (delta / 35) (k + 36)) (k + 36 * delta / (delta + 38))

-- 6.2, the decoder's main loop over the digits. An integer ends with a digit below its threshold.
run n out bias old_i i k w [] = cond (eqb k 36) (Some out) None
run n out bias old_i i k w (c ∷ rest) =
    elim (digit_value c) [
      | None ↦ None
      | Some digit ↦
        let i' = i + digit * w in
        cond (ltb maxint i') None (                                                   -- fail on overflow
          cond (ltb digit (threshold k bias)) (
            let points = length out + 1 in
            let n' = n + i' / points in
            cond (is_scalar n') (                                                     -- also below maxint
              run n' (insert (i' % points) n' out) (adapt (i' - old_i) points (eqb old_i 0))
                (i' % points + 1) (i' % points + 1) 36 1 rest) None)
          (cond (ltb maxint (w * (36 - threshold k bias))) None (                     -- fail on overflow
            run n out bias old_i i' (k + 36) (w * (36 - threshold k bias)) rest)))
    ]

-- The basic code points are those before the last delimiter, if there is one after the first place.
decode text = …  start (take place text) (drop (place + 1) text)  …

-- 6.3: one pass over the input for the code point n, and the rounds for n = m, m + 1, …
pass n b delta bias h (c ∷ rest) =
    cond (ltb c n) (cond (leb maxint delta) None (pass n b (delta + 1) bias h rest))  -- fail on overflow
      (cond (eqb c n)
        (after (integer bias delta) (pass n b 0 (adapt delta (h + 1) (eqb h b)) (h + 1) rest))
        (pass n b delta bias h rest))

rounds … input b n delta bias h =
    cond (leb (length input) h) (Some []) (
      elim (least n input) [                                                          -- m
        | None ↦ None
        | Some m ↦
          cond (ltb maxint (delta + (m - n) * (h + 1))) None (                        -- fail on overflow
            … pass m b (delta + (m - n) * (h + 1)) bias h input, and then rounds … (m + 1) (delta + 1) …)
      ])
```

```mermaid
flowchart LR
    src["<b>idna/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    specs["<b>idna/specs</b><br/>RFC 3492 as a definition"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    proofs["<b>idna/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

| Function | Promise |
|:--|:--|
| `punycode::encode` | The result is `encode` of the code points: the text, or `None` exactly where the definition's arithmetic would pass `maxint`, or if there are more than `maxint` code points |
| `punycode::encode_str` | The same, for the code points of a `str` |
| `punycode::decode` | The result is `decode` of the text: the code points, or `None` for a character that is no digit, a basic part that isn't ASCII, an integer that doesn't end, a code point that isn't a Unicode scalar value, and each overflow |
| `punycode::decode_to_string` | The same, as the UTF-8 of those code points |
| `uts46::verify_dns_length` | The result is `verify_dns_length` of [`idna/specs/Uts46.antt`](idna/specs/Uts46.antt): 1 to 253 bytes without the root label's dot, and 1 to 63 in each label |

Nothing panics, and every call ends. Each contract is an equation with the definition, so it says both when a function
fails and what it gives when it doesn't. Two more files are for callers:

| Lemma | Says |
|:--|:--|
| `encode-decodes`, in [`idna/specs/Roundtrip.antt`](idna/specs/Roundtrip.antt) | If `encode input ≡ Some text` and `decode text ≡ Some back`, then `back ≡ input` |
| [`idna/specs/Examples.antt`](idna/specs/Examples.antt) | Samples (A), (B), (L) and (S) of the RFC's section 7.1 and `bücher`, computed by the proof checker in both directions, and three texts that are refused |

[`example`](example) uses the first one for a function that encodes and decodes again.

**The law has two conditions, and the second can't be dropped.** With integers of 32 bits there are inputs that the
encoder accepts and whose text the decoder refuses: the encoder's `delta` just fits, and the decoder adds it to its own
`i`, which doesn't. An example is 3,998 times `a`, then U+0080, then U+1062CD. The Rust crate does the same, the
[tests](#tests) have this case, and it needs thousands of code points, so no label of a domain name is near it. What
is proved is that the decoder never returns anything else than the input.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definition and the contracts.** A proof shows that the code does what they say, not that they say what you
  want. They are the part to review: [`idna/specs/Punycode.antt`](idna/specs/Punycode.antt) beside the RFC, about 120
  lines, and the contracts in [`idna/src/punycode.rt`](idna/src/punycode.rt). That the definition is the RFC's is not
  proved, and can't be. The samples and the comparison with the Rust crate are the evidence for it.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The proofs say nothing about how long a call takes or what can be learnt from its timing. A program can still end
because it has no stack or heap left.

[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones:

| Code | Contracts and specification | Proofs |
|--:|--:|--:|
| 266 | 838 | 1,436 |

That is about five lines of proof for each line of code. The definition of Punycode is 120 of the lines in the middle
column, which also has the statements of the laws. The proof of the round trip is about 600 lines. The other long
proofs are those of the two main loops, which say that the code's state is the definition's at each step and that no sum
passes 64 bits, and the lemma that one variable-length integer is read back as the number that was written.

## Design

**The arithmetic has 64 bits, and the comparisons have the RFC's 32.** The RFC says where an implementation has to fail
on overflow, and this is where implementations go wrong: a sum that wraps before it is compared, or a check that is
one off. Here every sum and product is made in `u64`, where the proof shows that it can't wrap, and is then compared
with `maxint`. So the code fails exactly where the definition does, and the definition says it in natural numbers.

**Decoding is one loop over the digits.** The state is the RFC's: `n`, `i`, `bias`, and the digit's place `k` and weight
`w`. A digit below its threshold ends an integer, and then a code point goes into the output:

```mermaid
flowchart LR
    text["text"] --> split{"last <b>-</b><br/>after place 0?"}
    split -- "before it" --> basic["basic code points<br/>all ASCII, or fail"]
    split -- "after it, or all" --> digit["next digit<br/><b>i += digit · w</b>"]
    basic --> digit
    digit -- "digit ≥ t" --> more["<b>w ·= 36 − t</b><br/>k += 36"]
    more --> digit
    digit -- "digit &lt; t" --> put["<b>n += i / (len + 1)</b><br/>insert n at i mod (len + 1)<br/>adapt the bias"]
    put --> digit
    digit -- "i, w or n over maxint,<br/>no digit, no scalar value" --> fail["None"]
    put -- "text ends" --> out["code points"]
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class digit,more,put,basic step
    class out done
    class fail bad
```

**Encoding follows section 6.3**: the basic code points first, and then one pass over the input for each further code
point, from the smallest up. `delta` counts the steps that the decoder will make before the next insertion.

```mermaid
flowchart LR
    in["code points"] --> copy["copy the basic ones<br/>and a <b>-</b> if there are any"]
    copy --> least["<b>m</b> = the least one ≥ n<br/>delta += (m − n) · (h + 1)"]
    least --> pass["a pass over the input<br/>below m: delta += 1<br/>equal: <b>write delta</b>, adapt the bias"]
    pass -- "some are left" --> least
    pass -- "all are written" --> out["text"]
    least -- "over maxint" --> fail["None"]
    pass -- "over maxint" --> fail
    classDef step fill:#d0ebff,stroke:#1971c2,color:#1b1b1b
    classDef done fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class copy,least,pass step
    class out done
    class fail bad
```

**The round trip** is proved on the definition alone, in the way that the RFC explains the encoding: the decoder is a
machine whose state the encoder knows. The invariant says that the decoder's `<n, i>` is exactly `delta` steps before
the place where the next code point has to go, that both have the same bias, and that both agree on whether the next
adaptation is the first.

## API

| Part | Available |
|:--|:--|
| `idna::punycode` | `encode(&[char]) -> Option<String>`, `encode_str(&str) -> Option<String>`, `decode(&str) -> Option<Vec<char>>`, `decode_to_string(&str) -> Option<String>` |
| `idna::uts46` | `verify_dns_length(&str, bool) -> bool` |

As in the Rust crate, the functions of `punycode` take a label without `xn--`, keep the case of ASCII letters, and read
digits in both cases.

### What is missing

Most of the crate is, and all of what makes it IDNA:

- **`domain_to_ascii`, `domain_to_ascii_strict`, `domain_to_unicode`, `domain_to_ascii_cow`, `domain_to_ascii_from_cow`,
  `Config`, `Errors`, and `uts46::Uts46` with `AsciiDenyList`, `Hyphens`, `DnsLength`, `ErrorPolicy`,
  `ProcessingSuccess` and `ProcessingError`.** That is UTS #46: the mapping table, NFC, the validity criteria, the Bidi
  rule of RFC 5893 and the ContextJ rules of RFC 5892.
- A `no_std` build, and the crate's features.

Why it stops here. Version 1.1.0 has no data of its own: it gets mapping, normalization, joining types and Bidi classes
from ICU4X through the crate `idna_adapter`, whose version decides the version of Unicode, and its tests are those of
Unicode 16.0.0. Version 0.5.0 carries a mapping table of its own, of Unicode 13, takes NFC from `unicode-normalization`
0.1.22 and the Bidi classes from `unicode-bidi`, and is the version that
[RUSTSEC-2024-0421](https://rustsec.org/advisories/RUSTSEC-2024-0421.html) is about. A port of either needs a
normalization of the same Unicode version as its tables, with a definition that was read against the standard. The one
that exists for Rattle, [unicode-normalization-rattle](https://github.com/jiayaoqijia/unicode-normalization-rattle), is
of Unicode 18.0.0, so it fits neither. Each of the five parts also needs a written definition and a comparison of its
table with the Unicode data files. None of that was done to the standard of the Punycode here, so none of it is
shipped. `verify_dns_length` is the one step of UTS #46 that needs no data.

### Differences from the Rust crate

No difference in a result was found. These are known:

- For a text whose basic part has 2³² bytes or more, the crate's `decode` cuts that length to 32 bits before it
  divides by it. This port divides by the true length, as the definition does, so the two can differ there. That was
  not tested, since it needs 4 GiB of text. For 2³² code points or more, `encode` gives `None` in both.
- The Rust crate has a second, internal interface for its own `uts46`, with a limit of 1,000 code points for a label.
  The public functions have no such limit, and neither have these.
- The crate is stricter than the RFC in one place, and the definition follows the crate: a decoded number has to be a
  Unicode scalar value, so surrogates and numbers above U+10FFFF are refused. The RFC leaves that to the caller.
- The crate, like the RFC's own code, takes `oldi = 0` for "this is the first adaptation". The definition does too.

## Use it with an AI model

[`skills/idna-rattle`](skills/idna-rattle/SKILL.md) is a skill for Claude Code and other tools that read [Agent
Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function promises,
and how to use that in a proof. Copy the folder into your tool's folder of skills:

```bash
cp -r skills/idna-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Read a label from the command line, write its Punycode, and prove that reading it back can't give another label.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`idna/src`](idna/src) | The code, with its contracts |
| [`idna/specs`](idna/specs) | The definitions, the round trip and the samples |
| [`idna/proofs`](idna/proofs) | The proofs that the code gives what the definitions give |
| [`example`](example) | A small program with a contract and its proof, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the Rust crate |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |
| [`licenses`](licenses) | The licenses of the Rust crate |

## Tests

The proved program replays 228,717 cases, and compares each with what the Rust crate 1.1.0 gave: the text or the code
points, or that there are none. Among them are the sample strings of the RFC's section 7.1, every code point of the
first 768 and each 257th of the others alone and after an `a`, 4,260 random labels of up to 70 code points from eight
kinds of script, and longer ones up to 3,000. Each text that the crate encoded is decoded again as it is, in upper case,
and with one character changed, removed or added. There are also 6,150 texts that nothing encoded, long runs of one
digit that overflow `i`, the weight or the code point, texts for surrogates and for numbers above U+10FFFF, inputs
around the 3,855 code points where the encoder's `delta` first passes 32 bits, and the input from
[above](#what-is-proved) that the encoder accepts and the decoder refuses. For `verify_dns_length` there are names
around 63 and 253 bytes with and without the dot at the end, and 20,000 random ones. The [quickstart](#quickstart) has
the commands.

<details>
<summary><b>Thirty-eight planted bugs, and the build refused each of them</b></summary>

A contract can be proved and still say too little. As a check on that, these bugs were planted one at a time:

- `adapt` divides by 3 where it isn't the first time, leaves its loop at 456, or has a skew of 39
- `threshold` gives `k - bias` for `k = bias`
- the digit `0` has the value 27, and the value 26 is written as a letter
- the search for the last delimiter doesn't look at the first place
- `decode` compares `i` with 2³² − 2, or with 2³²
- it compares the weight with 2³², or the code point with 2³²
- it takes `oldi = 1` for the first adaptation
- it goes on two places after an insertion, or inserts one place late
- it multiplies the weight by `35 - t`
- it accepts a text whose last integer lacks a digit
- it takes a delimiter at the second place for none, or skips the first digit after the delimiter
- `decode_to_string` pushes another character
- the least code point is looked for above `n` only, or the larger of two is taken
- an integer is written with a division by `35 - t`, or ends one digit early
- `encode` compares `delta` with 2³² after the step and in the pass, the step with 2³² − 2, or the length with 2³²
- it adapts with `h + 2`, or takes `h = 0` for the first adaptation
- it adds 2 to `n` after a pass
- it writes no delimiter after a single basic code point
- a label of 64 bytes passes in the middle or at the end, and an empty last label passes
- a name of 254 bytes passes with a dot at the end, and one of 255 without
- the flag for the dot is turned round, and the dot is counted into the last label

Some proofs name the steps of the code, and the compiler names a step after the number that it compares with. Where a
bug changed such a number, the names in the proofs were changed with it, so that the proof was refused for the value
and not for a name. A build also refuses some changes that do no harm. Each bug was therefore read against its contract
too, and breaks it. One planted change was accepted, and rightly: `k > bias + 26` for `k >= bias + 26` in `threshold`
gives the same results. No bug was planted in `encode_str`, whose body is two calls without a number.

</details>

## Benchmarks

One call, and the lower the better. `Rust` is `idna` 1.1.0, compiled by rustc 1.97 with LTO. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too.

| Call | Label | This crate | Rust | Rust with AVX2 |
|:--|:--|--:|--:|--:|
| `encode` | 6 letters, 1 Latin | **86.3 ns** | 88.9 ns | 95.9 ns |
|  | 12 letters, 3 Latin | 242 ns | **219 ns** | 231 ns |
|  | 8 Cyrillic | 351 ns | **332 ns** | 344 ns |
|  | 8 Han | 536 ns | **500 ns** | 502 ns |
|  | 63 Han | 12.1 µs | **10.3 µs** | 11.9 µs |
|  | 1,000 mixed | 984 µs | **924 µs** | 982 µs |
| `decode` | 6 letters, 1 Latin | **54.5 ns** | 72.1 ns | 73.2 ns |
|  | 12 letters, 3 Latin | **137 ns** | 170 ns | 172 ns |
|  | 8 Cyrillic | **233 ns** | 281 ns | 284 ns |
|  | 8 Han | **358 ns** | 404 ns | 399 ns |
|  | 63 Han | **2.8 µs** | 4.57 µs | 4.63 µs |
|  | 1,000 mixed | **29.5 µs** | 138 µs | 135 µs |

These are the best of 27 runs on a shared cloud machine (Intel Xeon at 2.2 GHz), so small differences mean little. A
label is random lower-case letters with some code points of the script named, or only those. Decoding is faster here
because the code points go straight into the result, and encoding is a little slower. Both encoders pass over the
whole input once for each code point that isn't ASCII, so their time grows with the square of the length. So does the
time of decoding, since each code point is put into its place in a list: 262 kB took 0.7 s. A label of a domain name has
at most 63 bytes, so check the length first, with `verify_dns_length` or by hand. Nothing here uses SIMD. `bazel run //bench` and `cargo run --release` in `bench/rust` time the same source.

## FAQ

### Can I turn a domain name into its ASCII form with this?

Not by itself. That takes UTS #46: mapping, normalization and several checks on each label, and only then Punycode and
the prefix `xn--`. Those steps [are missing](#what-is-missing). Encoding a label without them gives names that
browsers and registries treat differently, so don't.

### Does decoding always return what was encoded?

If it returns anything, yes, and that is proved. For inputs of a few thousand code points it can return nothing, as
[above](#what-is-proved). The Rust crate behaves the same.

### Is it ready for production?

No. Rattle is a research preview, and this code has had no security audit and has no users yet.

### Can I use it from Rust or C?

No. Rattle looks like Rust, but it's a language of its own, and there is no C interface. Use `idna` there.

### Why is there an `unsafe` call?

A `String` has to be valid UTF-8, and checking the text again would take time. `String::from_utf8_unchecked` doesn't
check it, and the build asks for a proof instead. The proof says that the basic code points and the digits are ASCII.

### Do I have to read the proofs?

No. Each build checks them, and refuses a proof with a hole or with an axiom that the build file doesn't list. None
is listed here. Read the contracts in `src` and the definitions in `specs`.

### What happens if I change the code?

The build fails until the proofs fit again. `bazel run //idna:idna.dev` is faster than a build and lists the goals that
are open, but it gives no verdict.

### Why is there no CI badge?

There is no CI. Checking the proofs needs a large machine, so each version is built and tested on a Linux machine.

## Security

Nobody has audited this code. If you think that you have found a security bug, please report it
[privately](https://github.com/jiayaoqijia/idna-rattle/security/advisories/new), and not in a public issue.
[SECURITY.md](SECURITY.md) says what counts as one, and what a caller has to know. A contract that is proved but says
the wrong thing does count.

The Rust crate has one advisory, [RUSTSEC-2024-0421](https://rustsec.org/advisories/RUSTSEC-2024-0421.html), for
versions up to 0.5.0. It is about the processing of names, which this library doesn't have. What it means for a caller
of `punycode::decode` is in SECURITY.md.

## Contributing

Issues and pull requests are welcome. [CONTRIBUTING.md](CONTRIBUTING.md) says what a change needs.

## License and credits

idna-rattle is free software under the [GNU General Public License, version 3](LICENSE). You may use, study, change and
share it. If you distribute a program that contains it, that program has to be under a compatible license, with its
source.

The interface follows [`idna`](https://github.com/servo/rust-url/tree/main/idna), copyright (c) 2013-2025 The rust-url
developers, which is under the MIT or Apache-2.0 license, as you choose. Its authors have no part in this port.
[THIRD_PARTY.md](THIRD_PARTY.md) says what comes from where.

The layout of this page follows [mlkem-native](https://github.com/pq-code-package/mlkem-native) and
[ETH2030](https://github.com/alt-research/eth2030).
