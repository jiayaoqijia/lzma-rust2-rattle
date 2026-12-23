// Copyright 2026 The lzma-rust2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// `bench-rust DIR` times the Rust crate on the files in DIR. `bench-rust --make DIR` makes those files first, with
// the reference `xz`, which has to be on the PATH.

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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() > 2 && a[1] == "--make" {
        make(&a[2]);
        return;
    }
    times::all(a.get(1).map(|s| s.as_str()).unwrap_or("bench/data"));
}
