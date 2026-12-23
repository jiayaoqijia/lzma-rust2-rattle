# Third-party sources

What is new here is under the [GNU General Public License, version 3](LICENSE). This page lists what comes from
elsewhere, and whose terms still hold for it.

## The Rust crate `lzma-rust2`

By the authors of [hasenbanck/lzma-rust2](https://github.com/hasenbanck/lzma-rust2), itself a port of XZ for Java,
under the [Apache License 2.0](licenses/lzma-rust2/LICENSE).

| Files | Follow |
|:--|:--|
| `lzma_rust2/src` | The decoders of version 0.27.0: the names `LzmaReader`, `Lzma2Reader` and `XzReader`, the layout of the probabilities of the LZMA decoder, and the order in which a `.xz` file is read |

The code inside is new, and so are the definitions in `lzma_rust2/specs`, which follow the two documents below rather
than the crate.

`tests/oracle` and `bench/rust` depend on the crate, and `cargo` downloads it. No copy of it is in this repository.

## The LZMA specification and The .xz File Format

The LZMA specification, `lzma-specification.txt` of the [LZMA SDK](https://www.7-zip.org/sdk.html) by Igor Pavlov, is
in the public domain. [The .xz File Format](https://tukaani.org/xz/xz-file-format.txt), version 1.2.1, by Lasse
Collin and Igor Pavlov, is in the public domain too. The definitions in `lzma_rust2/specs` and the comments name their
parts and sections. No text of them is copied beyond the names of fields.

## `crc-rattle`

The folder `crc` is a copy of the `crc` package of [crc-rattle](https://github.com/jiayaoqijia/crc-rattle) at commit
b111da2, with its proofs, unchanged. It is under the same license and has the same authors. Its own sources are the
Rust crate `crc` (Copyright 2017 crc-rs Developers, under [MIT](licenses/crc/LICENSE-MIT) or
[Apache-2.0](licenses/crc/LICENSE-APACHE)) and the catalog of the Rust crate `crc-catalog` (Copyright 2019 Akhil
Velagapudi, under [MIT](licenses/crc-catalog/LICENSE-MIT) or [Apache-2.0](licenses/crc-catalog/LICENSE-APACHE)), as
its THIRD_PARTY.md says. Its license is also in [`licenses/crc-rattle`](licenses/crc-rattle).

## `sha2-rattle`

The folder `sha256` is a copy of the `sha256` package of [sha2-rattle](https://github.com/jiayaoqijia/sha2-rattle) at
commit e30a266, with its proofs, unchanged. It is under the same license and has the same authors. It comes from
[openssl-rattle](https://github.com/jiayaoqijia/openssl-rattle), and its code is a modified port of OpenSSL's
`crypto/sha/sha256.c`, Copyright The OpenSSL Project Authors, under the [Apache License 2.0](licenses/openssl/LICENSE),
as its THIRD_PARTY.md says. Its license is also in [`licenses/sha2-rattle`](licenses/sha2-rattle).

## Other Rattle ports

- From [ruzstd-rattle](https://github.com/jiayaoqijia/ruzstd-rattle), at commit 8f1023a, under the same license and by
  the same authors: the definition `grow` and the code and proof of `copy_match` (`lzma_rust2/proofs/Copy.antt` and
  `Match.antt`), the proof of `read` of the readers, and the shape of `tests/vector_test`, `bench`, `example`, the
  documents and the script of the planted bugs.

## Needed to build

[Rattle](https://github.com/anthropics/rattle) and its standard library are under the [Apache License
2.0](licenses/rattle/LICENSE). They aren't part of this repository, but a program that you build contains parts of
them.
