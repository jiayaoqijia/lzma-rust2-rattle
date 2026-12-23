---
name: lzma-rust2-rattle
description: "Use lzma-rust2-rattle, a proved LZMA, LZMA2 and XZ decoder for Rattle with the interface of the Rust crate `lzma-rust2`: decode_lzma, decode_lzma2, decode_xz and LzmaReader, Lzma2Reader and XzReader over a slice, with the CRC-32, CRC-64 and SHA-256 checks of .xz. Use when Rattle code (.rt files) has to decompress .xz, .lzma or raw LZMA2 data from any source without panics or overflows, when porting Rust code that uses `lzma-rust2` to decode, or when a proof has to bound the output or rely on a piece of the format."
license: GPL-3.0-only
---

# lzma-rust2-rattle

The decoders of the Rust crate `lzma-rust2` 0.27.0, for `.lzma` files, raw LZMA2 streams and `.xz` files. Every
function is proved to end and never to panic, for every input. `.lzma` and raw LZMA2 are proved to decode exactly as
the LZMA specification defines them, and a whole `.xz` file is proved to decode as The .xz File Format defines it.

## Set up

Rattle builds on x86-64 Linux only. On another system, work in a Linux machine that has a built checkout of
[Rattle](https://github.com/anthropics/rattle). This library is proved with Rattle's commit `3237c1496`.

1. Look for a checkout of `lzma-rust2-rattle`. If there is none, clone
   `https://github.com/jiayaoqijia/lzma-rust2-rattle.git` beside the project.
2. Add this to the project's `MODULE.bazel`, with the real paths. Every module has to use the same `rattle`.

   ```starlark
   bazel_dep(name = "rattle")
   local_path_override(module_name = "rattle", path = "../rattle/rattle")

   bazel_dep(name = "lzma_rust2_rattle")
   local_path_override(module_name = "lzma_rust2_rattle", path = "../lzma-rust2-rattle")
   ```

3. Add `"@lzma_rust2_rattle//lzma_rust2"` to the `deps` of the target in `BUILD.bazel`, beside
   `"@rattle//library/std"`.

[`example`](../../example) is a whole program with contracts and their proofs. Copy from it, since every build of the
library checks it.

## Call it

```rattle
use lzma_rust2::{decode_lzma, decode_lzma2, decode_xz, Error, XzReader};

// A .xz file, into a new Vec of at most `limit` bytes; more is an error.
let data: Result<Vec<u8>, Error> = decode_xz(input, 1 << 20);

// A .lzma file, and a raw LZMA2 stream with its dictionary size.
let a = decode_lzma(input, 1 << 20);
let b = decode_lzma2(input, 1 << 16, 1 << 20);

// The same, read in pieces: the reader decodes the whole input first.
let mut r = XzReader::new(input, 1 << 20)?;
let got = r.read(&mut piece);               // 0 at the end
```

- **The output is at most the limit**: LZMA2 and `.xz` grow their buffer as it is needed; a `.lzma` file takes its
  limit, or its stated size if smaller, at once. A `.xz` file can need about twice the limit while a block is joined.
- **Errors are values**, one of five: `Eof` (cut short), `Data` (damaged), `Check` (a CRC or a hash differs),
  `Unsupported` (a filter, a check type or a flag that the port lacks) and `Limit` (more than `limit` bytes).
- **Strict**: a range decoder that doesn't end with a code of 0, an LZMA2 chunk that doesn't use up its bytes, and an
  Index or sizes that don't match the blocks are refused, as the documents say.
- No BCJ or delta filters, no encoders, no multithreading, no LZIP, and no readers over an `io::Read`.

## Prove with it

| Call | Contract |
|:--|:--|
| `decode_lzma(input, limit)` | `result ≡ lzma_file input.now limit`, the whole `Result` |
| `decode_lzma2(input, dict, limit)` | `result ≡ bytes_of (lzma2 input.now dict limit)`, the whole `Result` |
| `decode_xz(input, limit)` | `result ≡ xz_file input.now limit`, the whole `Result`, and `result ≡ Ok v → length v ≤ limit` |
| `XzReader::new(input, limit)` | The same as `LzmaReader::new`, with `xz_file input.now limit` |
| `LzmaReader::new(input, limit)` | Ok with `out ≡ v` and `pos ≡ 0` when `lzma_file input.now limit ≡ Ok v`; the definition's `Err e` otherwise |
| `Lzma2Reader::new(input, dict, limit)` | The same, with `bytes_of (lzma2 input.now dict limit)` |
| `read(buf)` of each reader | `result ≡ min (length buf.old) (left)`, and `buf.new ≡ take result (drop pos out) ++ drop result buf.old` |
| `lzma::copy_match(out, d, off, ml)` | needs `1 ≤ off ≤ d` and `d + ml ≤ length out`; `out.new ≡ grow (take d out.old) off ml ++ drop (d + ml) out.old` |
| `xz::varint(input, i)` | `result ≡ varint input.now i` |
| `xz::dict_of(b)` | needs `b ≤ 40`; `result ≡ dict_of b`, below `2 ^ 32` |

The definitions are in `Rattle.lzma_rust2.specs`; import them in a clause with
`ghost { from Rattle.lzma_rust2.specs use grow };`. `Rattle.lzma_rust2.specs.Lemmas` has `varint-byte`, that a byte
below 128 is a whole integer, `dict_of-least`, that a dictionary has at least 4 KiB, and `check_size-most`.

## Don't

- Don't pass a limit that you can't afford: a `.lzma` file may take it at once, and the others may grow to it.
- Don't take the time of a call as independent of the data. It isn't proved.
