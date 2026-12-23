// Copyright 2026 The lzma-rust2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

//! Writes the cases that tests/vector_test checks: .lzma files, raw LZMA2 streams and .xz files, made by the crate's
//! own encoders and by the reference `xz`, and damaged copies of them, each with what the crate and the reference
//! decode it to. Every test file is made here, from a fixed seed; none is kept in the repository.
//!
//! The file named on the command line gets, for each case:
//!
//! - its name: one byte of length, then the name;
//! - its format: one byte, 0 for .lzma, 1 for raw LZMA2 and 2 for .xz, then four bytes of the dictionary size,
//!   little-endian, which only raw LZMA2 uses;
//! - the input: four bytes of length, then the bytes;
//! - the crate's answer, then the reference's: one byte, 1 if it decoded and 0 if not, four bytes of the output's
//!   length and eight of its FNV-1a hash, all 0 on an error.
//!
//! Both decode into at most 4 MiB, as `vector_test` does. A case is kept only when the two give the same answer, since
//! decoders judge a damaged file differently. `xz` has to be on the PATH.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::num::NonZeroU64;
use std::process::{Command, Stdio};

use lzma_rust2::{
    CheckType, FilterConfig, Lzma2Options, Lzma2Reader, Lzma2Writer, LzmaOptions, LzmaReader, LzmaWriter,
    XzOptions, XzReader, XzWriter,
};

const LIMIT: usize = 4 << 20;

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        let x = self.0;
        (x ^ (x >> 29)).wrapping_mul(0xbf58476d1ce4e5b9) ^ (x >> 32)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn hash(data: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in data {
        h = (h ^ b as u64).wrapping_mul(0x100000001b3);
    }
    h
}

fn take_all(mut r: impl Read) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = vec![0u8; 65536];
    loop {
        match r.read(&mut buf) {
            Ok(0) => return Some(out),
            Ok(n) => {
                out.extend_from_slice(&buf[..n]);
                if out.len() > LIMIT {
                    return None;
                }
            }
            Err(_) => return None,
        }
    }
}

/// What the crate decodes the input to.
fn by_crate(format: u8, dict: u32, input: &[u8]) -> Option<Vec<u8>> {
    let out = std::panic::catch_unwind(|| match format {
        0 => LzmaReader::new_mem_limit(input, u32::MAX, None).ok().and_then(take_all),
        1 => take_all(Lzma2Reader::new(input, dict, None)),
        _ => take_all(XzReader::new(input, true)),
    });
    out.ok().flatten()
}

fn run_xz(args: &[String], input: &[u8]) -> Option<Vec<u8>> {
    let mut child = Command::new("xz")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("xz");
    let mut stdin = child.stdin.take().unwrap();
    let data = input.to_vec();
    let writer = std::thread::spawn(move || {
        let _ = stdin.write_all(&data);
    });
    let out = child.wait_with_output().expect("xz");
    let _ = writer.join();
    if out.status.success() { Some(out.stdout) } else { None }
}

/// What the reference `xz` decodes it to, or nothing if it refuses it or would give more than 4 MiB.
fn by_reference(format: u8, dict: u32, input: &[u8]) -> Option<Vec<u8>> {
    let mut args: Vec<String> = vec!["-d".into(), "-c".into(), "-q".into(), "-q".into(), "--memlimit=0".into()];
    match format {
        0 => args.push("--format=lzma".into()),
        1 => {
            args.push("--format=raw".into());
            args.push(format!("--lzma2=dict={}", dict.max(4096)));
        }
        _ => {
            args.push("--format=xz".into());
            args.push("-T1".into());
        }
    }
    run_xz(&args, input).filter(|o| o.len() <= LIMIT)
}

fn compress_xz(args: &[String], input: &[u8]) -> Vec<u8> {
    let mut all: Vec<String> = vec!["-c".into(), "-q".into(), "-T1".into()];
    all.extend_from_slice(args);
    run_xz(&all, input).unwrap_or_else(|| panic!("xz {:?}", args))
}

const WORDS: [&str; 24] = [
    "the", "range", "coder", "of", "literals", "and", "matches", "with", "a", "window", "distance", "match",
    "length", "state", "chunk", "block", "decoder", "in", "Rattle", "proof", "is", "to", "be", "checked",
];

fn data(kind: u64, n: usize, r: &mut Rng) -> Vec<u8> {
    let mut v = Vec::with_capacity(n);
    match kind {
        0 => v.resize(n, 0),
        1 => (0..n).for_each(|_| v.push(r.next() as u8)),
        2 => {
            while v.len() < n {
                let w = WORDS[r.below(WORDS.len() as u64) as usize];
                v.extend_from_slice(w.as_bytes());
                v.push(if r.below(12) == 0 { b'\n' } else { b' ' });
                if r.below(40) == 0 {
                    v.extend_from_slice(format!("{}", r.below(100000)).as_bytes());
                }
            }
            v.truncate(n);
        }
        3 => {
            let p = 1 + r.below(40) as usize;
            let pat: Vec<u8> = (0..p).map(|_| r.next() as u8).collect();
            (0..n).for_each(|i| v.push(pat[i % p]));
        }
        4 => {
            let k = 2 + r.below(14);
            (0..n).for_each(|_| v.push(b'a' + r.below(k) as u8));
        }
        5 => {
            let mut x: u32 = r.next() as u32;
            while v.len() < n {
                x = x.wrapping_add(1 + r.below(3) as u32);
                v.extend_from_slice(&x.to_le_bytes());
            }
            v.truncate(n);
        }
        _ => {
            // Pieces of the other kinds, and copies of earlier pieces.
            while v.len() < n {
                let m = 1 + r.below(2000) as usize;
                if !v.is_empty() && r.below(3) == 0 {
                    let from = r.below(v.len() as u64) as usize;
                    let len = m.min(v.len() - from);
                    let piece = v[from..from + len].to_vec();
                    v.extend_from_slice(&piece);
                } else {
                    let piece = data(r.below(6), m, r);
                    v.extend_from_slice(&piece);
                }
            }
            v.truncate(n);
        }
    }
    v
}

static WRITTEN: AtomicUsize = AtomicUsize::new(0);
static LEFT_OUT: AtomicUsize = AtomicUsize::new(0);

fn put(file: &mut Vec<u8>, name: &str, format: u8, dict: u32, input: &[u8]) {
    let answers = [by_crate(format, dict, input), by_reference(format, dict, input)];
    if answers[0] != answers[1] {
        LEFT_OUT.fetch_add(1, Ordering::Relaxed);
        return;
    }
    WRITTEN.fetch_add(1, Ordering::Relaxed);
    let name = name.as_bytes();
    file.push(name.len().min(255) as u8);
    file.extend_from_slice(&name[..name.len().min(255)]);
    file.push(format);
    file.extend_from_slice(&dict.to_le_bytes());
    file.extend_from_slice(&(input.len() as u32).to_le_bytes());
    file.extend_from_slice(input);
    for answer in answers {
        match answer {
            Some(out) => {
                file.push(1);
                file.extend_from_slice(&(out.len() as u32).to_le_bytes());
                file.extend_from_slice(&hash(&out).to_le_bytes());
            }
            None => file.extend_from_slice(&[0; 13]),
        }
    }
}

fn damage(input: &[u8], r: &mut Rng) -> Vec<u8> {
    let mut v = input.to_vec();
    match r.below(6) {
        0 if !v.is_empty() => {
            let i = r.below(v.len() as u64) as usize;
            v[i] ^= 1 << r.below(8);
        }
        1 if !v.is_empty() => {
            let i = r.below(v.len() as u64) as usize;
            v[i] = r.next() as u8;
        }
        2 => {
            let k = r.below(v.len() as u64 + 1) as usize;
            v.truncate(k);
        }
        3 => {
            for _ in 0..1 + r.below(4) {
                v.push(r.next() as u8);
            }
        }
        4 if v.len() > 24 => {
            // Damage the start, where the headers are.
            let i = r.below(24) as usize;
            v[i] ^= 1 << r.below(8);
        }
        _ => {
            for _ in 0..1 + r.below(8) {
                if v.is_empty() {
                    break;
                }
                let i = r.below(v.len() as u64) as usize;
                v[i] ^= r.next() as u8;
            }
        }
    }
    v
}

fn options(r: &mut Rng) -> LzmaOptions {
    let mut o = LzmaOptions::with_preset(r.below(10) as u32);
    if r.below(3) == 0 {
        o.lc = r.below(5) as u32;
        o.lp = r.below(5 - o.lc as u64) as u32;
        o.pb = r.below(5) as u32;
    }
    if r.below(3) == 0 {
        o.dict_size = 4096 << r.below(10);
    }
    o
}

fn lzma_file(d: &[u8], o: &LzmaOptions, known: bool) -> Vec<u8> {
    let mut w = LzmaWriter::new_use_header(Vec::new(), o, if known { Some(d.len() as u64) } else { None }).unwrap();
    w.write_all(d).unwrap();
    w.finish().unwrap()
}

fn lzma2_raw(d: &[u8], o: LzmaOptions, chunk: Option<u64>) -> Vec<u8> {
    let opts = Lzma2Options { lzma_options: o, chunk_size: chunk.and_then(NonZeroU64::new) };
    let mut w = Lzma2Writer::new(Vec::new(), opts);
    w.write_all(d).unwrap();
    w.finish().unwrap()
}

fn xz_file(d: &[u8], o: LzmaOptions, check: CheckType, block: Option<u64>) -> Vec<u8> {
    let opts = XzOptions { lzma_options: o, check_type: check, block_size: block.and_then(NonZeroU64::new), filters: Vec::new() };
    let mut w = XzWriter::new(Vec::new(), opts).unwrap();
    w.write_all(d).unwrap();
    w.finish().unwrap()
}

fn main() {
    let path = std::env::args().nth(1).expect("name the file to write");
    if let Some(dir) = std::path::Path::new(&path).parent() {
        std::fs::create_dir_all(dir).expect("folder");
    }
    let rounds: usize = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(300);
    let mut r = Rng(0x6c7a6d6132727374);
    let mut file = Vec::new();
    let mut good: Vec<(u8, u32, Vec<u8>)> = Vec::new();
    let sizes = [0usize, 1, 2, 3, 7, 16, 100, 255, 1000, 4096, 20000, 70000, 131072, 140000, 300000, 2100000];
    let checks = [CheckType::None, CheckType::Crc32, CheckType::Crc64, CheckType::Sha256];
    let check_names = ["none", "crc32", "crc64", "sha256"];
    let mut count = 0usize;
    for round in 0..rounds {
        let kind = r.below(7);
        let n = if round < sizes.len() * 2 { sizes[round % sizes.len()] } else { sizes[r.below(sizes.len() as u64) as usize] };
        let n = if n > 1000 { n - r.below(n as u64 / 4) as usize } else { n };
        let d = data(kind, n, &mut r);
        let mut add = |file: &mut Vec<u8>, good: &mut Vec<(u8, u32, Vec<u8>)>, name: String, f: u8, dict: u32, z: Vec<u8>| {
            put(file, &name, f, dict, &z);
            count += 1;
            good.push((f, dict, z));
        };
        // .lzma, by the crate and by xz.
        let o = options(&mut r);
        let known = r.below(2) == 0;
        let z = lzma_file(&d, &o, known);
        add(&mut file, &mut good, format!("crate lzma lc {} lp {} pb {} known {} kind {} n {}", o.lc, o.lp, o.pb, known, kind, n), 0, 0, z);
        let level = r.below(10);
        let z = compress_xz(&[format!("--format=lzma"), format!("-{}", level)], &d);
        add(&mut file, &mut good, format!("xz lzma -{} kind {} n {}", level, kind, n), 0, 0, z);
        // Raw LZMA2.
        let o = options(&mut r);
        let dict = o.dict_size;
        let chunk = if r.below(2) == 0 { Some(dict as u64 + r.below(100000)) } else { None };
        let z = lzma2_raw(&d, o, chunk);
        add(&mut file, &mut good, format!("crate lzma2 dict {} chunk {:?} kind {} n {}", dict, chunk, kind, n), 1, dict, z);
        let level = r.below(10);
        let dict = 4096u32 << r.below(12);
        let z = compress_xz(&[format!("--format=raw"), format!("--lzma2=preset={},dict={}", level, dict)], &d);
        add(&mut file, &mut good, format!("xz lzma2 -{} dict {} kind {} n {}", level, dict, kind, n), 1, dict, z);
        // .xz, with each check.
        let c = r.below(4) as usize;
        let o = options(&mut r);
        let block = if r.below(2) == 0 { Some(o.dict_size as u64 + r.below(200000)) } else { None };
        let z = xz_file(&d, o, checks[c], block);
        add(&mut file, &mut good, format!("crate xz {} block {:?} kind {} n {}", check_names[c], block, kind, n), 2, 0, z);
        let c = r.below(4) as usize;
        let level = r.below(10);
        let mut args = vec![format!("--format=xz"), format!("-{}", level), format!("--check={}", check_names[c])];
        if r.below(2) == 0 {
            args.push(format!("--block-size={}", 1000 + r.below(300000)));
        }
        let z = compress_xz(&args, &d);
        add(&mut file, &mut good, format!("xz {} kind {} n {}", args.join(" "), kind, n), 2, 0, z);
        if round % 6 == 0 {
            // A filter before LZMA2, which this port does not have.
            let f = if r.below(2) == 0 { "--x86" } else { "--delta=dist=4" };
            let z = compress_xz(&[format!("--format=xz"), f.to_string(), format!("--lzma2=preset=1")], &d);
            put(&mut file, &format!("filter {} kind {} n {}", f, kind, n), 2, 0, &z);
            count += 1;
            let z = xz_file(&d, LzmaOptions::with_preset(1), CheckType::Crc32, None);
            let mut opts = XzOptions::with_preset(1);
            opts.filters = vec![FilterConfig::new_delta(1 + r.below(8) as u32)];
            let mut w = XzWriter::new(Vec::new(), opts).unwrap();
            w.write_all(&d).unwrap();
            let zf = w.finish().unwrap();
            put(&mut file, &format!("filter crate delta kind {} n {}", kind, n), 2, 0, &zf);
            count += 1;
            // Two streams, with stream padding between them.
            let pad = 4 * r.below(3) as usize;
            let mut v = z.clone();
            v.resize(v.len() + pad, 0);
            v.extend_from_slice(&good[good.len() - 1].2);
            put(&mut file, &format!("two streams pad {}", pad), 2, 0, &v);
            count += 1;
            good.push((2, 0, v));
        }
    }
    // Damaged copies of the good inputs.
    for k in 0..good.len() * 3 {
        let (f, dict, g) = &good[k % good.len()];
        if g.len() > 400000 {
            continue;
        }
        let v = damage(g, &mut r);
        put(&mut file, &format!("damaged {}", k % good.len()), *f, *dict, &v);
        count += 1;
    }
    // Random bytes after a header.
    for k in 0..rounds {
        let f = r.below(3) as u8;
        let mut v: Vec<u8> = match f {
            0 => vec![0x5d, 0, 0, 1, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff],
            1 => vec![],
            _ => vec![0xfd, b'7', b'z', b'X', b'Z', 0, 0, 1, 0x69, 0x22, 0xde, 0x36],
        };
        let n = r.below(64) as usize;
        (0..n).for_each(|_| v.push(r.next() as u8));
        put(&mut file, &format!("noise {}", k), f, 1 << 16, &v);
        count += 1;
    }
    std::fs::write(&path, &file).expect("write");
    let _ = count;
    eprintln!("{} cases", WRITTEN.load(Ordering::Relaxed));
    eprintln!("files left out, since decoders judge a damaged file differently: {}", LEFT_OUT.load(Ordering::Relaxed));
}
