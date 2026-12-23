// Copyright 2026 The lzma-rust2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Times decoding the files in bench/data, which rust/ makes with the reference `xz`: see README.md. This file also
// compiles against the Rust crate `lzma-rust2`, with which it compares, through rust/src/api.rs.

use crate::api;
use std::hint::black_box;
use std::time::Instant;

const RUNS: usize = 9;

const FILES: [&str; 7] = [
    "text-1m-6.xz", "text-1m-9e.xz", "mixed-1m-6.xz", "binary-1m-1.xz", "random-1m-0.xz", "text-4k-6.xz",
    "text-1m-6.lzma",
];

// Files that `--make` builds by hand to time how decoding grows: n, 2n and 4n tiny Blocks in one Stream (with an
// Index of as many records), Streams of one Block each, and one-byte LZMA2 chunks in one Block.
const GROWTH: [&str; 9] = [
    "blocks-1000.xz", "blocks-2000.xz", "blocks-4000.xz", "streams-1000.xz", "streams-2000.xz", "streams-4000.xz",
    "chunks-10000.xz", "chunks-20000.xz", "chunks-40000.xz",
];

pub fn all(dir: &str) {
    for name in FILES {
        if !one(dir, name) {
            return;
        }
    }
    for name in GROWTH {
        if !one(dir, name) {
            return;
        }
    }
}

fn one(dir: &str, name: &str) -> bool {
    let path = format!("{}/{}", dir, name);
    let input = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => {
            println!("cannot read {}: make bench/data first", path);
            return false;
        }
    };
    let lzma = name.ends_with(".lzma");
    let n = api::decode(lzma, &input);
    // Enough rounds for about 20 ms a run.
    let t = Instant::now();
    black_box(api::decode(lzma, black_box(&input)));
    let once = t.elapsed().as_nanos() as u64;
    let rounds = if once == 0 { 1000 } else { (20_000_000 / once).max(1).min(100000) };
    let mut best = u64::MAX;
    for _ in 0..RUNS {
        let t = Instant::now();
        for _ in 0..rounds {
            black_box(api::decode(lzma, black_box(&input)));
        }
        best = best.min(t.elapsed().as_nanos() as u64);
    }
    let ns = best / rounds;
    let mbs = if ns == 0 { 0 } else { n as u64 * 1000 / ns };
    println!("{:<16} {:>8} bytes {:>10}.{} µs {:>6} MB/s", name, n, ns / 1000, (ns % 1000) / 100, mbs);
    true
}
