// Copyright 2026 The lzma-rust2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// `bench-rust DIR` times the Rust crate on the files in DIR. `bench-rust --make DIR` makes those files first, with
// the reference `xz`, which has to be on the PATH, and builds the files of the growth table by hand.

mod api;
#[path = "../../src/times.rs"]
mod times;

use std::io::Write;
use std::process::{Command, Stdio};

const WORDS: [&str; 16] = [
    "the", "range", "coder", "of", "literals", "and", "matches", "with", "a", "window", "distance", "length", "chunk",
    "state", "decoder", "proof",
];

fn data(kind: &str, n: usize) -> Vec<u8> {
    let mut s: u64 = 20261223;
    let mut next = move || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        s >> 33
    };
    let mut v = Vec::with_capacity(n);
    while v.len() < n {
        match kind {
            "text" => {
                v.extend_from_slice(WORDS[next() as usize % WORDS.len()].as_bytes());
                v.push(if next() % 12 == 0 { b'\n' } else { b' ' });
            }
            "binary" => v.extend_from_slice(&((v.len() as u32 / 4) * 3 + (next() % 4) as u32).to_le_bytes()),
            "random" => v.push(next() as u8),
            _ => {
                let m = 1 + next() as usize % 200;
                if v.len() > 1000 && next() % 2 == 0 {
                    let from = next() as usize % (v.len() - m);
                    let piece = v[from..from + m].to_vec();
                    v.extend_from_slice(&piece);
                } else {
                    (0..m).for_each(|_| v.push(b'a' + (next() % 20) as u8));
                }
            }
        }
    }
    v.truncate(n);
    v
}

fn make(dir: &str) {
    std::fs::create_dir_all(dir).expect("folder");
    for (name, kind, n, args) in [
        ("text-1m-6.xz", "text", 1 << 20, ["-6", "--format=xz"]),
        ("text-1m-9e.xz", "text", 1 << 20, ["-9e", "--format=xz"]),
        ("mixed-1m-6.xz", "mixed", 1 << 20, ["-6", "--format=xz"]),
        ("binary-1m-1.xz", "binary", 1 << 20, ["-1", "--format=xz"]),
        ("random-1m-0.xz", "random", 1 << 20, ["-0", "--format=xz"]),
        ("text-4k-6.xz", "text", 4096, ["-6", "--format=xz"]),
        ("text-1m-6.lzma", "text", 1 << 20, ["-6", "--format=lzma"]),
    ] {
        let mut child = Command::new("xz")
            .args(["-q", "-c", "-T1"])
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("xz");
        let input = data(kind, n);
        let mut stdin = child.stdin.take().unwrap();
        let w = std::thread::spawn(move || stdin.write_all(&input).unwrap());
        let out = child.wait_with_output().unwrap();
        w.join().unwrap();
        std::fs::write(format!("{}/{}", dir, name), out.stdout).unwrap();
    }
}

// ---- .xz files built by hand, for the growth table (The .xz File Format, version 1.2.1)

fn crc32(b: &[u8]) -> u32 {
    let mut c = !0u32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { (c >> 1) ^ 0xedb8_8320 } else { c >> 1 };
        }
    }
    !c
}

fn varint(v: &mut Vec<u8>, mut n: u64) {
    while n >= 0x80 {
        v.push(n as u8 | 0x80);
        n >>= 7;
    }
    v.push(n as u8);
}

// LZMA2 data of `chunks` uncompressed chunks of one byte each, the first one resetting the dictionary.
fn lzma2(chunks: usize) -> (Vec<u8>, Vec<u8>) {
    let (mut v, mut out) = (Vec::new(), Vec::new());
    for i in 0..chunks {
        let b = b'a' + (i % 26) as u8;
        v.extend_from_slice(&[if i == 0 { 1 } else { 2 }, 0, 0, b]);
        out.push(b);
    }
    v.push(0);
    (v, out)
}

// A Block with one LZMA2 filter (4 KiB dictionary) and a CRC32 check, with its Unpadded and Uncompressed Sizes.
fn block(chunks: usize) -> (Vec<u8>, u64, u64) {
    let mut v = vec![2, 0, 0x21, 1, 0, 0, 0, 0];
    let c = crc32(&v);
    v.extend_from_slice(&c.to_le_bytes());
    let (data, out) = lzma2(chunks);
    v.extend_from_slice(&data);
    let unpadded = v.len() as u64 + 4;
    while v.len() % 4 != 0 {
        v.push(0);
    }
    v.extend_from_slice(&crc32(&out).to_le_bytes());
    (v, unpadded, out.len() as u64)
}

fn stream(blocks: usize, chunks: usize) -> Vec<u8> {
    let mut v = vec![0xfd, b'7', b'z', b'X', b'Z', 0, 0, 1];
    v.extend_from_slice(&crc32(&[0, 1]).to_le_bytes());
    let mut index = vec![0];
    varint(&mut index, blocks as u64);
    for _ in 0..blocks {
        let (b, unpadded, size) = block(chunks);
        v.extend_from_slice(&b);
        varint(&mut index, unpadded);
        varint(&mut index, size);
    }
    while index.len() % 4 != 0 {
        index.push(0);
    }
    let c = crc32(&index);
    index.extend_from_slice(&c.to_le_bytes());
    v.extend_from_slice(&index);
    let mut tail = ((index.len() / 4 - 1) as u32).to_le_bytes().to_vec();
    tail.extend_from_slice(&[0, 1]);
    v.extend_from_slice(&crc32(&tail).to_le_bytes());
    v.extend_from_slice(&tail);
    v.extend_from_slice(b"YZ");
    v
}

fn growth(dir: &str) {
    for n in [1000, 2000, 4000] {
        std::fs::write(format!("{}/blocks-{}.xz", dir, n), stream(n, 1)).unwrap();
        std::fs::write(format!("{}/streams-{}.xz", dir, n), stream(1, 1).repeat(n)).unwrap();
    }
    for n in [10000, 20000, 40000] {
        std::fs::write(format!("{}/chunks-{}.xz", dir, n), stream(1, n)).unwrap();
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() > 2 && a[1] == "--make" {
        make(&a[2]);
        growth(&a[2]);
        return;
    }
    times::all(a.get(1).map(|s| s.as_str()).unwrap_or("bench/data"));
}
