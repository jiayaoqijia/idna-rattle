# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

## What is proved

**Encoding gives exactly the text that the definition gives, or nothing where it gives nothing.** That holds for every
slice of code points. The contracts are in [`idna/src/punycode.rt`](idna/src/punycode.rt), and the definition is
[`idna/specs/Punycode.antt`](idna/specs/Punycode.antt), which follows sections 5 and 6 of RFC 3492.

**Decoding gives exactly the code points that the definition gives, or nothing where it gives nothing.** So it accepts
exactly the texts that the definition allows. Nothing is returned for a character that is no digit, a basic part that
isn't ASCII, an integer that doesn't end, a number that is no Unicode scalar value, and each overflow.

**Every overflow is where the RFC puts it.** The definition compares natural numbers with 2³² − 1 in the four places
where section 6 says "fail on overflow", and for the number of code points. The code computes in 64 bits, is proved
not to wrap there, and is proved to fail in exactly those cases.

**What is decoded from an encoded text is what was encoded.** This is `encode-decodes` in
[`idna/specs/Roundtrip.antt`](idna/specs/Roundtrip.antt), a theorem about the definition. It is conditional: if `encode`
gives a text and `decode` gives code points for it, then they are the input. For some inputs of thousands of code
points `decode` gives nothing, so the condition can't be dropped. The [README](README.md#what-is-proved) has one.

**The length check gives exactly what its definition gives**, which is in
[`idna/specs/Uts46.antt`](idna/specs/Uts46.antt).

**They never panic, and always end.**

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, and with Rattle's standard library.
- It reaches down to the x86-64 executable.
- One function has an `unsafe` block, which turns bytes into a `String`. The build asks for a proof that they are valid
  UTF-8, and has it. No crate calls foreign code, sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Is the definition that of RFC 3492? | It was written from the RFC and read against it. The proof checker computes four of the RFC's samples from it in both directions, and 228,717 cases agree with the Rust crate |
| Does `decode` read every text that `encode` writes? | No, and it isn't true for integers of 32 bits. The program that writes the tests checks it for each of its inputs of up to 3,000 code points, with the Rust crate. Nothing is proved about where it starts to fail |
| Is the text that `encode` writes the only one for its code points? | Nothing. `decode` reads other texts for the same code points, such as upper-case digits |
| Does it behave as the Rust crate does? | 228,717 cases give the same results. The contracts say nothing of the crate |
| Is a name valid for IDNA, or safe to show to a user? | Nothing. UTS #46 [is missing](README.md#what-is-missing) |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved. Decoding inserts into a vector, so its time can grow with the square of the length |
| Does the time depend on the data? | Yes |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** [`idna/specs/Punycode.antt`](idna/specs/Punycode.antt) is the part to read beside the RFC.
  [`idna/specs/Examples.antt`](idna/specs/Examples.antt) has known texts that the proof checker computes from it.
- **The contracts.** A proof shows that the code does what they say, not that they say what you want.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The definitions of Rattle**: what that form means, the logic, and the contracts of the standard library.
- **The machine model**: an x86-64-v3 processor and Linux, as Rattle describes them.
- **The build**: Rattle's own executable, Bazel and its caches.

## Known problems

- Rattle is a research preview. Its authors list known holes, such as stale proof caches, and expect more.
- The proofs were checked with commit `3237c1496` of Rattle only, and on one kind of machine.
- The last check used Bazel's disk cache from earlier builds.

## Check it yourself

The [quickstart](README.md#quickstart) has the steps. Trust Bazel's exit status: `bazel build //...` ends with 0 only
if every proof was accepted. If any axiom was used, Rattle prints it and lists it in `NAME.verdict.axioms`. There
should be none.
