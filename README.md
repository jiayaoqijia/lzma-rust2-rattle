<p align="center">
  <img src="docs/logo.svg" width="112" alt="" />
</p>

<h1 align="center">lzma-rust2-rattle</h1>

<p align="center">
  <strong>An LZMA, LZMA2 and XZ decoder that is safe for any input, proved</strong>
  <br />
  The Rust crate <a href="https://github.com/hasenbanck/lzma-rust2"><code>lzma-rust2</code></a>'s decoders, rewritten in <a href="https://github.com/anthropics/rattle">Rattle</a>
</p>

<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/proofs-machine--checked-brightgreen" alt="proofs: machine-checked" /></a>
  <img src="https://img.shields.io/badge/any%20input-no%20panic%2C%20no%20overflow-brightgreen" alt="any input: no panic, no overflow" />
  <img src="https://img.shields.io/badge/unsafe-none-brightgreen" alt="unsafe: none" />
  <img src="https://img.shields.io/badge/axioms-none-brightgreen" alt="axioms: none" />
  <a href="#tests"><img src="https://img.shields.io/badge/tested%20against%20lzma--rust2%200.27.0%20and%20xz%205.4.5-6%2C887%20files-blue" alt="tested against lzma-rust2 0.27.0 and xz 5.4.5: 6,887 files" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-research%2C%20unaudited-orange" alt="status: research, unaudited" /></a>
</p>

<p align="center">
  <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56"><img src="https://img.shields.io/badge/Rattle-3237c1496-blue?logo=anthropic&amp;logoColor=white" alt="Rattle: 3237c1496" /></a>
  <a href="https://github.com/hasenbanck/lzma-rust2"><img src="https://img.shields.io/badge/port%20of-lzma--rust2-dea584?logo=rust&amp;logoColor=white" alt="port of: lzma-rust2" /></a>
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
> **Proved, for every input:** decoding ends, never panics or overflows, writes only into its output, and gives at
> most the limit that it was given. **Proved exactly, against the LZMA specification:** the range
> decoder and the update of a probability; bit trees, reverse bit trees, direct bits and matched literals; the lengths,
> the distances, the four repeat distances and the states; a match, as a copy one byte at a time; and the whole of a
> `.lzma` file and of a raw LZMA2 stream, `decode_lzma` and `decode_lzma2`, with every chunk rule of LZMA2. **Proved
> exactly, against the .xz file format:** the whole of a `.xz` file, `decode_xz`: its streams and their padding, the
> Stream Header and Footer, the blocks with their headers, sizes, padding and CRC-32, CRC-64 or SHA-256 checks, the
> Index against the blocks, and the variable-length integers. **Only tested, not proved:** that the definitions say
> what the two documents mean, which 6,887 files compare with the crate and the reference `xz`. **Missing:** the BCJ
> and delta filters, the encoders, multithreading, LZIP, and reading from an `io::Read`: the readers decode the whole
> input first. **Limits:** the output is at most the limit that you give. LZMA2 and `.xz` grow their output as it is
> needed, doubling it; a `.lzma` file takes its limit, or its stated size if smaller, up front. A `.xz` file can need
> up to about twice the limit in memory for a moment, while the last block is joined to the output.

`lzma-rust2` is a pure Rust port of LZMA, LZMA2 and XZ from XZ for Java. This port decodes `.lzma` files with a known
or an unknown size, raw LZMA2 streams with any dictionary, and `.xz` files with one or more streams, stream padding,
blocks with or without their sizes, and the None, CRC-32, CRC-64 and SHA-256 checks.

```rust
use lzma_rust2::{decode_lzma, decode_lzma2, decode_xz, XzReader};

let a: Vec<u8> = decode_xz(&file, 1 << 20)?;         // at most 1 MiB, or an error
let b: Vec<u8> = decode_lzma(&old, 1 << 20)?;        // a .lzma file
let c: Vec<u8> = decode_lzma2(&raw, 1 << 16, 4096)?; // a raw LZMA2 stream, with its dictionary size

let mut r = XzReader::new(&file, 1 << 20)?;           // the same, read in pieces
let mut piece = [0u8; 4096];
let got = r.read(&mut piece);
```

| Claim | Basis |
|:--|:--|
| For any input, it ends, nothing panics or overflows, and nothing is written outside the output | **Proved** |
| It gives no more bytes than the limit, and no match reaches before the start of its window | **Proved** |
| `decode_lzma` gives exactly the `.lzma` file that the specification defines, or its error | **Proved** |
| `decode_lzma2` gives exactly the LZMA2 stream that the format defines, or its error | **Proved** |
| `decode_xz` gives exactly the `.xz` file that the format defines, or its error | **Proved** |
| A byte below 128 is a whole integer, and a dictionary has at least 4 KiB | **Proved**, and offered to callers as lemmas |
| The definitions agree with two other decoders | **Tested**, on 6,887 files against the crate and the reference `xz` |
| From 1.1 to 1.35 times slower than the crate; time grows in proportion to the blocks, streams and chunks | **Measured**, on one machine |

## Features

- **`.lzma`, raw LZMA2 and `.xz`**, with every `lc`, `lp` and `pb` that the format allows and any dictionary up to
  4 GiB.
- **Checks on the data**: the CRC-32 of each header, the CRC-32, CRC-64 or SHA-256 of each block, the sizes in a Block
  Header, the Index against the blocks, the Backward Size, the flags of the footer against the header, the padding,
  the end of every range decoder, and every chunk rule of LZMA2.
- **One error for each kind of fault**, from five: `Eof`, `Data`, `Check`, `Unsupported` and `Limit`, so that a
  program can tell a truncated file from a damaged one and from a filter that it lacks.
- **No `unsafe`**, and no dependencies but copies of [crc-rattle](https://github.com/jiayaoqijia/crc-rattle)'s proved
  CRC and [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle)'s proved SHA-256.

## Quickstart

You need x86-64 Linux with AVX2, gcc, Python 3, [Rust](https://rustup.rs), [Bazelisk](https://bazel.build/install/bazelisk),
installed as `bazel`, and for the tests and benchmarks the reference `xz` on your `PATH`. Rattle has no package
manager and no binary release, so build its compiler from source first. That takes four to six hours, needs 32 GiB of
memory, and has to be done once. Rattle's
[README](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
says more.

All of it, from Rattle to the benchmarks. Clone Rattle, build it, get this repository beside it, check every proof,
and run the tests:

```bash
# Rattle, at the commit that this repository is proved with
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

# This repository, beside it
git clone https://github.com/jiayaoqijia/lzma-rust2-rattle.git
cd lzma-rust2-rattle
bazel build //...
bazel run //example

# Compress data with xz and with the crate, damage copies of it, and write what the crate and xz decode them to;
# then replay them with the proved program
(cd tests/oracle && cargo run --release -- ../vectors/cases.bin 300)
bazel run //tests/vector_test -- $PWD/tests/vectors/cases.bin

# Compare the speed with the Rust crate
(cd bench/rust && cargo run --release -- --make ../data)
bazel run //bench -- $PWD/bench/data
(cd bench/rust && cargo run --release -- ../data)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release --target-dir target-avx2 -- ../data)
```

The first build also checks the proofs of Rattle's standard library, which took about 10 minutes here. This
library's own proofs take about 10 minutes more.

### In your own project

Add both modules to your `MODULE.bazel`, with the paths of your checkouts:

```starlark
bazel_dep(name = "rattle")
local_path_override(module_name = "rattle", path = "../rattle/rattle")

bazel_dep(name = "lzma_rust2_rattle")
local_path_override(module_name = "lzma_rust2_rattle", path = "../lzma-rust2-rattle")
```

and depend on the library in your `BUILD.bazel`:

```starlark
load("@rattle//bazel:rules.bzl", "rattle_binary")

rattle_binary(
    name = "app",
    deps = [
        "@rattle//library/std",
        "@lzma_rust2_rattle//lzma_rust2",
    ],
)
```

## Formal verification

`bazel build` checks the proof of every contract, and makes no executable if one fails. The crate root has
`#![total]`, so every function is proved to end and never to panic, for every input, with every index in range and
every addition and shift within its type.

```mermaid
flowchart LR
    src["<b>lzma_rust2/src</b><br/>code with contracts"] --> rattle["<b>rattle</b><br/>the compiler"]
    crc["<b>crc</b>, <b>sha256</b><br/>proved checks"] --> rattle
    rattle --> goals["proof goals"]
    goals --> antt{"<b>AnTT</b><br/>the proof checker"}
    specs["<b>lzma_rust2/specs</b><br/>LZMA and .xz, as definitions"] --> antt
    proofs["<b>lzma_rust2/proofs</b><br/>answers to the goals"] --> antt
    antt -- "each goal is proved" --> exe["x86-64 executable"]
    antt -- "a goal is open" --> stop["no executable"]
    classDef good fill:#d3f9d8,stroke:#2b8a3e,color:#1b1b1b
    classDef bad fill:#ffe3e3,stroke:#c92a2a,color:#1b1b1b
    class exe good
    class stop bad
```

### What is proved

The definitions are in [`lzma_rust2/specs/Lib.antt`](lzma_rust2/specs/Lib.antt). They follow two public documents and
name their parts: the LZMA specification of the LZMA SDK (`lzma-specification.txt`, in the public domain), and
[The .xz File Format](https://tukaani.org/xz/xz-file-format.txt), version 1.2.1.

| Function | Promise |
|:--|:--|
| `decode_lzma`, `LzmaReader::new` | Exactly `lzma_file`: the bytes of a `.lzma` file, or `Eof`, `Data`, `Unsupported` or `Limit`; a reader holds those bytes from place 0 exactly when the definition gives them, and else the definition's error |
| `decode_lzma2`, `Lzma2Reader::new` | Exactly `lzma2`: the bytes of a raw LZMA2 stream, chunk by chunk, or its error, held by the reader in the same way |
| `decode_xz`, `XzReader::new` | Exactly `xz_file`: the bytes of a `.xz` file, or its error, held by the reader in the same way |
| `read`, `remaining` of each reader | Copy exactly the next bytes, `min` of the room and what is left, and move on by as many |
| `rc::Rc::init`, `normalize`, `bit` | The start of a range decoder, a shift of a byte below 2 ^ 24, and one bit with the update of its probability |
| `rc::Rc::tree`, `rtree`, `direct`, `matched` | Bit trees with the highest or the lowest bit first, direct bits, and a literal matched against a byte |
| `lzma::kind_of`, `len_of`, `distance`, `reps` | What a symbol is, its length, its distance, and the repeat distances after it |
| `lzma::after_lit`, `after_match`, `after_rep`, `after_short` | The 12 states |
| `lzma::copy_match` | `grow`: each byte of a match is the byte `off` before it, as if copied one at a time |
| `lzma::run`, `finish`, `raw` | Symbols until the bytes wanted, and the end of a stream, with each way that it may end |
| `lzma2::hdr`, `chunk`, `step`, `lzma2` | A chunk header with what it resets, a chunk, and the whole stream (section 5.3.1 and liblzma's rules) |
| `xz::varint`, `opt_vi` | A variable-length integer of up to 9 bytes, without a 0 at its end (section 1.2) |
| `xz::sheader`, `footer` | The Stream Header and Footer, with their CRC-32, flags and Backward Size (2.1.1, 2.1.2) |
| `xz::bheader`, `dict_of` | The Block Header, its sizes and its one LZMA2 filter, and the dictionary of its properties (3.1, 5.3.1) |
| `xz::check`, `crc32`, `crc64` | The check of a block: CRC-32, CRC-64 or SHA-256 of its bytes (3.4) |
| `xz::record`, `index_end`, `index` | The Index: its records against the blocks, its padding and its CRC-32 (4) |
| `xz::block`, `stream`, `file` | `xblock`, `xstream`, `xz_file`: a block with its sizes, padding and check (3), a stream of blocks, Index and footer (2.1), and streams with their padding (2.2) |
| `lzma2::room`, `target` | The output grows to what a chunk needs, at most the limit, keeping its bytes |

[`lzma_rust2/specs/Lemmas.antt`](lzma_rust2/specs/Lemmas.antt) proves, for callers, that a byte below 128 is a whole
variable-length integer, `varint-byte`; that a dictionary has at least 4 KiB, `dict_of-least`; and that a check has at
most 32 bytes. The [example](example) uses the second.

### What is tested only

That the definitions say what the LZMA specification and the .xz format mean. The tests compare them with the crate
and the reference `xz`.

### What the proofs rest on

> [!NOTE]
> Formal verification is never absolute. It moves the trust from the code to a smaller set of things.

- **The definitions.** A proof shows that the code does what they say, not that they say what the documents mean.
  They are the part to review, in [`lzma_rust2/specs`](lzma_rust2/specs), and the 6,887 files check them against two
  decoders.
- **`crc` and `sha256`.** The checks call copies of [crc-rattle](https://github.com/jiayaoqijia/crc-rattle) and
  [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle), whose contracts the same build proves.
- **Rattle.** The proof is as good as AnTT's checker, the front end that reads the source, the contracts of the
  standard library, and the model of the processor and of Linux. Rattle's [threat
  model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
  lists these, with the holes that are known.
- **The whole program.** Rattle gives its guarantee to an executable, and the contracts of a library hold in one that
  it has verified. [`tests/vector_test`](tests/vector_test) is such a program.

The time that a call takes depends on the data. A program can still end because it has no stack or heap left.
[SOUNDNESS.md](SOUNDNESS.md) has the whole list.

## What it took

Lines, without comments and blank ones, of `lzma_rust2` alone:

| Code | Contracts | Definitions of the formats and lemmas for callers | Invariants and proofs |
|--:|--:|--:|--:|
| 1,028 | 217 | 527 | 1,935 |

The range decoder and the symbols came quickly once each was a function of its own whose contract is one line of the
definition. The work was in the joins. A run of symbols ends in one of five ways, so its definition gives the way with
the state, and the proof of `raw` follows it case by case. LZMA2 needed a definition by fuel, one chunk at a time, with
lemmas that move the output of a chunk into the whole. The `.xz` headers were written so that every byte is read
through one function whose contract is the byte of the definition, and then the tactic proved most of them alone.
For the whole `.xz` file, each block decodes into a buffer of its own and gives it back, so that the contracts of
`block`, `stream` and `file` are equations, and the loops over blocks and streams follow definitions by fuel, a step
lemma for each way out of a loop.

## Design

The decoder takes the output buffer as its dictionary: a `.lzma` file is decoded straight into a buffer of `limit`
bytes, or of its size if that is known and smaller, which a match copies within, and which is cut to the bytes that
came out. LZMA2 grows its buffer before each chunk to what the chunk says it holds, doubling it where it can and never
past `limit`, so a small file needs little memory whatever the limit. A match that
overlaps itself copies `off` bytes at a time, which is the same as one at a time, and the proof says so. A chunk of
LZMA2 that resets the dictionary starts a new window at its place, so no match reaches before it. A `.xz` file is
decoded block by block, each into a buffer of its own, whose check is taken there and which is then joined to the
output.

The readers decode the whole input when they are made and then hand it out in pieces. That is why they need a limit.

## API

| Part | Available |
|:--|:--|
| Functions | `decode_lzma`, `decode_lzma2`, `decode_xz`, and the pieces in `rc`, `lzma`, `lzma2` and `xz` |
| `LzmaReader`, `Lzma2Reader`, `XzReader` | `new` over a slice, with a limit; `read`, `remaining` |
| `Error` | `Eof`, `Data`, `Check`, `Unsupported`, `Limit` |

### What is missing

- The BCJ filters (x86, ARM, ARM64, ARM-Thumb, PowerPC, IA-64, SPARC, RISC-V) and the delta filter: a block that uses
  one gives `Unsupported`.
- The encoders, multithreaded decoding, LZIP, and preset dictionaries.
- The readers over an `io::Read`: they decode from a slice into memory first.

## Use it with an AI model

[`skills/lzma-rust2-rattle`](skills/lzma-rust2-rattle/SKILL.md) is a skill for Claude Code and other tools that read
[Agent Skills](https://agentskills.io). It tells the model how to add the library to a project, what each function
promises, and how to use that in a proof. In Claude Code:

```
/plugin marketplace add jiayaoqijia/lzma-rust2-rattle
/plugin install lzma-rust2-rattle@lzma-rust2-rattle
```

Or copy the folder into your tool's folder of skills:

```bash
cp -r skills/lzma-rust2-rattle ~/.claude/skills/
```

Then ask for what you need, for example:

> Unpack the .xz logs that my service receives into at most 4 MiB each, and prove that it never needs more.

Rattle's own [two skills](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56/skills)
help with the language and its proofs, so install them too.

## Layout

| Folder | Contents |
|:--|:--|
| [`lzma_rust2/src`](lzma_rust2/src) | The code, with its contracts |
| [`lzma_rust2/specs`](lzma_rust2/specs) | LZMA, LZMA2 and `.xz` as definitions, and the lemmas for callers |
| [`lzma_rust2/proofs`](lzma_rust2/proofs) | The loop invariants and the proofs of the code |
| [`crc`](crc), [`sha256`](sha256) | The copies of crc-rattle's CRC and sha2-rattle's SHA-256, with their proofs |
| [`example`](example) | A small program with contracts and their proofs, to start from |
| [`skills`](skills) | The [skill for AI models](#use-it-with-an-ai-model) |
| [`tests/oracle`](tests/oracle) | A Rust program that writes test cases with the crate and the reference `xz` |
| [`tests/vector_test`](tests/vector_test) | The proved program that replays them |
| [`bench`](bench) | The benchmarks, here and in Rust |

## Tests

The proved program replays files that [`tests/oracle`](tests/oracle) writes, and compares what it decodes with what the
Rust crate 0.27.0 and the reference `xz` 5.4.5 decoded: whether each decodes, and the length and hash of the output.
Every test file is made by that program when the tests run, from a fixed seed, and none is kept in the repository.
The oracle compresses zeros, random bytes, text, repeated patterns, small alphabets, counters and mixed data of 0 bytes
to 2 MiB, with the crate's encoders at random `lc`, `lp`, `pb` and dictionaries and with `xz` at levels 0 to 9, as
`.lzma` files with and without their size, as raw LZMA2 and as `.xz` files with each of the four checks. It joins
streams with padding, adds files with BCJ and delta filters, and damages copies of every file: a bit flipped, a byte
changed, several bytes changed, cut short, or bytes added at the end.

| Set | Files | Passed |
|:--|--:|--:|
| The [quickstart](#quickstart)'s, 300 rounds | 6,887 | 6,887 |

Most of the files are damaged on purpose. The oracle keeps a file only when the crate and `xz` give the same answer,
and the port has to give it too. Files left out, since decoders judge a damaged file differently: 730. A file with a
filter that the port lacks passes when it is refused as `Unsupported`; there were 94.

<details>
<summary><b>30 planted bugs that the build refused with a false goal</b></summary>

Each bug went into a copy of the code, one at a time, and the trial of its function was run on it. Here are the 30
that the build refused with an open goal of a contract, or with a proof that a value breaks:

| Bug | What refused it |
|:--|:--|
| `xz::sheader` always says `Unsupported` | The goal `result ≡ sheader inp i`, on a valid header |
| `rc::Rc::direct` takes a 1 only when the code is above the half range | The invariant of the loop of direct bits |
| `lzma::after_short` gives state 10 after a match state | The goal `result ≡ after_short st`, over the values shown |
| `lzma::reps` also swaps the third and fourth distances at a repeat of the second | The goal `result ≡ reps k r`, over the values shown |
| `lzma::len_of` reads the tree of long lengths one place early | The goal `result ≡ len_of …` |
| `lzma::distance` reads the tree of the 4 lowest bits one place early | The goal `result ≡ distance …` |
| `lzma::run` lets a match reach one byte before the window | The proof of the invariant of the run, at a window of 1 byte |
| `lzma::raw` takes a dictionary of at least 2 KiB, not 4 | The goal `got (raw …)` |
| `lzma2::hdr` keeps 4 bits of the size out, not 5 | The goal `result ≡ hdr_of …` |
| `lzma2::chunk` lets an LZMA chunk end with a code that isn't 0 | The goal `chunk_got (lchunk …)` |
| `lzma2::room` may leave the buffer one byte short | The goal `need ≤ length out.new` |
| `lzma2::target` can give one byte less than needed | The goal `need ≤ result` |
| `lzma2::lzma2` says `Limit` a byte early | The proof of that goal, over the values shown |
| `xz::varint` takes a 0 byte at the end of an integer of two bytes | The goal `result ≡ varint inp i` |
| `xz::sheader` takes check type 11 for SHA-256, not 10 | The goal `result ≡ sheader inp i` |
| `xz::footer` reads the Backward Size without its 1 | The goal `result ≡ footer …` |
| `xz::bheader` reads the flag of the Uncompressed Size from bit 6 | The goal `result ≡ bheader inp i` |
| `xz::index_end` pads 4 bytes where it needs none | The goal `result ≡ idx_end …` |
| `xz::check` compares a CRC-64 with the CRC-32 of the bytes | The goal `result ≡ check_ok …` |
| `xz::block` takes an Uncompressed Size one more than its data | The goal `result ≡ xblock …` |
| `xz::block` takes a Compressed Size larger than its data | The goal `result ≡ xblock …` |
| `xz::block` reads the check before the Block Padding | The goal `result ≡ xblock …` |
| `xz::block` counts the padding in the Unpadded Size | The goal `result ≡ xblock …` |
| `xz::stream` refuses a stream with no blocks | The goal `result ≡ xstream …` |
| `xz::file` refuses a file of 32 bytes, one empty stream | The goal `result ≡ xz_file …` |
| `decode_xz` always gives an error | The goal `result ≡ xz_file …` |
| `decode_lzma2` always gives an error | The goal `result ≡ bytes_of (lzma2 …)` |
| `XzReader::read` moves on one byte too far | The invariant `pos ≤ length out` |
| `Lzma2Reader::new` always gives an error | The goal that the reader holds the definition's bytes when it gives them |

Four harmless changes were accepted, as they should be: `<=` for `<` in the size of `decode_lzma`'s output and in
`XzReader::read`, `n >= limit / 2 + 1` for `n > limit / 2` in `target`, and Block Padding counted without the Block
Header, whose size is a multiple of 4. Thirteen bugs were refused only because a hand-written proof no longer fit the
code, and aren't counted: one in `Rc::bit`, two in `Rc::normalize`, one in `Rc::matched`, one that made `Rc::init`
always give an error, one that made `LzmaReader::new` always give one and one that made `XzReader::new` do so; in
`lzma2::lzma2`, a byte too many at the end; in `xz::stream`, a block that may fill the whole limit, an Index checked
against a byte more of each block, and a byte of 1 taken for the start of the Index; and in `xz::file`, Stream
Padding at the start, and an error always. A fourteenth, an `Rc::init` that always gives `Eof`, was refused with an
open goal but also broke the name of a fact in a hand-written proof, so it isn't counted either. The logs of the
counted bugs have no `has no field`.

</details>

## Benchmarks

Microseconds to decode each file into a new buffer, and the lower the better. The files are 1 MiB, or 4 KiB,
compressed by `xz` 5.4.5 at the level in their name; `bench/rust -- --make` makes them. `Rust` is `lzma-rust2` 0.27.0,
compiled by rustc 1.97 with LTO, reading with `XzReader` or `LzmaReader` into a `Vec`. Rattle always assumes a
processor with AVX2, and the last column lets rustc assume it too. Each figure is the best of five runs, each the best
of nine, of the three taken in turn on a machine that other jobs were using.

| File | Port | Rust | Rust, AVX2 | Port against the faster Rust |
|:--|--:|--:|--:|:--|
| text, `.xz` level 6 | 17,595 | 14,472 | 14,631 | 1.22× slower |
| text, `.xz` level 9e | 17,586 | 14,704 | 14,912 | 1.20× slower |
| mixed data, `.xz` level 6 | 43,704 | 32,438 | 32,793 | 1.35× slower |
| binary, `.xz` level 1 | 37,911 | 33,629 | 34,140 | 1.13× slower |
| random bytes, `.xz` level 0 | 4,019 | 3,512 | 3,475 | 1.16× slower |
| text of 4 KiB, `.xz` level 6 | 84.0 | 64.8 | 64.9 | 1.30× slower |
| text, `.lzma` level 6 | 14,067 | 12,577 | 12,766 | 1.12× slower |

The port is slower than the crate on every file, by 1.1 to 1.35 times. Its range decoder and its symbols are written
as small functions with one contract each, and nothing was done yet to make them fast; where the time goes has not been
measured. The output now grows as it is needed instead of being zeroed up to the limit first, which made the file of
4 KiB 3.3 times faster than before (280 µs), and a `.xz` block is decoded into a buffer of its own and then copied to
the output, which costs a copy of the bytes. Under load the figures vary by up to 50% from run to run. Run it on your
machine with the commands of the [quickstart](#quickstart).

### Growth

Inputs that a stranger could send, made of the same small piece n, 2n and 4n times, built by hand by
`bench/rust -- --make`: a stream of tiny blocks of one byte each, which gives an Index of as many records; streams of
one such block each; and one block of LZMA2 chunks of one byte each, the smallest that LZMA2 allows, since a chunk
can't be empty. Microseconds, best of five runs, as above.

| Input | n | 2n | 4n | Ratio for each doubling | Rust, 4n |
|:--|--:|--:|--:|:--|--:|
| Blocks, and Index records, n = 1,000 | 3,613 | 7,154 | 14,376 | 1.98, 2.01 | 10,154 |
| Streams, n = 1,000 | 8,438 | 16,896 | 33,403 | 2.00, 1.98 | 11,631 |
| LZMA2 chunks, n = 10,000 | 152 | 291 | 585 | 1.92, 2.01 | 6,522 |

Each grows in proportion to its input. A stream costs the port about 8 µs against the crate's 3: each of its five
CRC-32 calls and its new buffers cost more here, and this was not made faster. Many small chunks are faster here than
in the crate.

## FAQ

**Why does it refuse some damaged files?** Because the documents say to: a range decoder whose code isn't 0 at the
end, a chunk of LZMA2 that doesn't use up its bytes, a variable-length integer that ends in a 0 byte, a Block Header
whose sizes don't match the block, and an Index that doesn't match the blocks are all refused.

**Can a file make it use much memory?** No more than the limit for the output, which LZMA2 and `.xz` grow as it is
needed and a `.lzma` file takes at once; a `.xz` file needs up to about twice it while a block is joined to the
output. The probabilities of
the LZMA decoder take at most 28 KiB, and the `.xz` decoder keeps two numbers for each block for the Index.

**Is there another XZ decoder in Rattle?** [rattle-gz](https://github.com/babang1da/rattle-gz) has an XZ tool. This
port was written apart from it and takes nothing from it.

**Is it constant time?** No. Compression isn't secret-safe anyway: don't decode secrets next to an attacker's data.

## Security

Please report security bugs [privately on GitHub](https://github.com/jiayaoqijia/lzma-rust2-rattle/security/advisories/new)
and not in a public issue. [SECURITY.md](SECURITY.md) says more.

## Contributing

[CONTRIBUTING.md](CONTRIBUTING.md) says how to build, test and propose a change.

## License and credits

GPL-3.0-only, see [LICENSE](LICENSE). The decoder follows the Rust crate
[`lzma-rust2`](https://github.com/hasenbanck/lzma-rust2) by its authors, itself a port of XZ for Java, under
Apache-2.0, whose license is in [`licenses/lzma-rust2`](licenses/lzma-rust2), the LZMA specification by Igor Pavlov, and The .xz File
Format by Lasse Collin and Igor Pavlov. The CRC is [crc-rattle](https://github.com/jiayaoqijia/crc-rattle)'s and the
SHA-256 [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle)'s. [THIRD_PARTY.md](THIRD_PARTY.md) has the details.
