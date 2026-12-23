# What the proofs show

Rattle checks a proof about each program that it builds. This page says what the proofs here claim, what they rest on
and what they leave open. Rattle's own [threat
model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md)
has the details.

> [!IMPORTANT]
> **Only tested, not proved:** that the definitions say what the LZMA specification and the .xz format mean, on
> 6,887 files against the crate and the reference `xz`. **Missing:** the BCJ and delta
> filters, the encoders, multithreading, LZIP and preset dictionaries. **Neither proved nor tested:** anything about
> time.

## What is proved

**Every function ends and never panics, for every input.** The crate root has `#![total]`, so this holds for each
function, the public ones and those inside. Every index, every subtraction, every shift and every cast is proved to be
in range, so a damaged or hostile file can't make the decoder read or write out of bounds, overflow, or loop forever.

**The output stays within what it was given.** Each decoder gives at most `limit` bytes. A `.lzma` file is decoded
into a buffer of its limit, or its stated size if smaller, allocated once; LZMA2 grows its buffer before each chunk,
never past the limit, and `room` is proved to keep the bytes that were there. A match is checked against the start of its window and the dictionary before it is
copied, and `copy_match` asks for that in its contract.

**`.lzma` and raw LZMA2 are decoded exactly.** `decode_lzma` is proved equal to `lzma_file`, and `decode_lzma2` to
`lzma2`, two definitions in [`lzma_rust2/specs/Lib.antt`](lzma_rust2/specs/Lib.antt) of the whole `Result`: the bytes,
or the error, in the order in which the code finds it. They are built from smaller definitions, each of which names
the part of the LZMA specification (`lzma-specification.txt` of the LZMA SDK) that it follows:

- the range decoder: its start from five bytes, normalization below 2 ^ 24, a bit with an 11-bit probability and the
  move of that probability by a 32nd, and direct bits;
- bit trees with the highest or the lowest bit first, and a literal matched against the byte at the first repeat
  distance;
- what a symbol is, from its first bits; the lengths, from 2 to 273; the distances, from a slot, a reverse tree and
  direct bits; the four repeat distances; and the 12 states;
- `grow`: a match of `ml` bytes at distance `off`, each byte the one `off` before it. `copy_match`, which copies `off`
  bytes at a time, is proved to give exactly that, so an overlapping match repeats as a byte-by-byte copy does;
- a run of symbols, with each of the five ways that it may end, and the end of a stream of known or unknown size;
- for LZMA2 (section 5.3.1 of the .xz format, and the rules of liblzma's decoder): the header of a chunk, what it
  resets, which chunk must come first, the chunk of bytes as they are, and the LZMA chunk, whose range decoder must end
  with a code of 0 exactly at the end of its bytes.

**Each piece of a `.xz` file is read exactly.** These follow The .xz File Format, version 1.2.1, and each code
function is proved equal to its definition, with its error:

- `varint` (1.2): an integer of up to 9 bytes, that doesn't end in a 0 byte;
- `sheader` and `footer` (2.1.1, 2.1.2): the magic bytes, the flags and their CRC-32, the Backward Size against the
  Index, and the flags of the footer against those of the header;
- `bheader` and `dict_of` (3.1, 5.3.1): the size of a Block Header, its flags, its optional sizes, its one filter,
  which must be LZMA2, the dictionary of its properties, the padding and the CRC-32;
- `check` (3.4): the CRC-32, CRC-64 or SHA-256 of a block, little-endian for the CRCs;
- `record`, `index_end` and `index` (4): each record against its block, then the padding and the CRC-32;
- `block`, `stream` and `file` (3, 2.1, 2.2): a block with the sizes its header gives, its padding and its check; a
  stream of blocks up to the Index, the Index against them and the footer; and streams with their padding. `decode_xz`
  is proved equal to `xz_file`, the whole `Result`, and `XzReader::new` holds its bytes from place 0 exactly when the
  definition gives them.

**The checks are the CRC-32, CRC-64 and SHA-256 of the data.** `crc32` and `crc64` call a copy of
[crc-rattle](https://github.com/jiayaoqijia/crc-rattle), proved equal to its definition of a CRC with the parameters of
CRC-32/ISO-HDLC and CRC-64/XZ; SHA-256 calls a copy of [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle),
proved equal to FIPS 180-4.

**Every program that Bazel builds here has no undefined behaviour, whatever its input.** Those are the ones in
`example`, `tests/vector_test` and `bench`. None reads or writes out of bounds, or uses freed or uninitialised memory.

- The proof covers a program with every crate below it, `crc` and `sha256` included, and with Rattle's standard
  library.
- It reaches down to the x86-64 executable.
- No crate sets `proved = False`, lists modules as `unproved` or adds an axiom.

A program of yours that uses the library needs its own build, and gets its own proof.

## What is not proved

| Question | What there is instead |
|:--|:--|
| Do the definitions say what the documents mean? | They follow them section by section, and 6,887 files compare them with two other decoders |
| How much memory does it take? | At most the limit for the output; a `.xz` file can need about twice it while a block is joined. Not proved |
| Does it behave as the Rust crate does? | On every file that the tests keep, where the crate and the reference `xz` give the same answer, the port gives it too. Files left out, since decoders judge a damaged file differently: 730 |
| Does the time depend on the data? | Yes |
| Is it fast? | [Benchmarks](README.md#benchmarks), and nothing is proved |
| Can a program run out of memory or stack? | Nothing. Either one ends the program, and the theorem allows that |

## What the proofs rest on

- **The definitions.** A proof shows that the code does what they say, not that they say what the two documents
  mean. They are short, and name their sections, so that they can be read against the documents.
- **`crc` and `sha256`**, copies of crc-rattle and sha2-rattle, whose contracts the same build proves.
- **AnTT**, which checks the proofs. It is new.
- **Rattle's front end**, which turns the source into the form that the proofs are about. It isn't proved correct, and
  is known to compile some programs wrongly. Such a program still gets its proof, but of something other than what the
  source says. The tests run a program that was proved, so they would show a wrong result.
- **The contracts of Rattle's standard library**, for slices, `Vec` and `copy_within`, and its model of the processor
  and of Linux.

## How the build was checked

Bugs were planted in the code, one at a time, and the build was run on each: see [the README](README.md#tests). A bug
counts only if the build refused it with an open goal or a proof that a value breaks.
