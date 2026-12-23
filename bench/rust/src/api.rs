// Copyright 2026 The lzma-rust2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The call that the benchmark times, here with the Rust crate.

use std::io::Read;

pub fn decode(lzma: bool, input: &[u8]) -> usize {
    let mut v = Vec::new();
    let r = if lzma {
        match lzma_rust2::LzmaReader::new_mem_limit(input, u32::MAX, None) {
            Ok(mut d) => d.read_to_end(&mut v),
            Err(e) => Err(e),
        }
    } else {
        lzma_rust2::XzReader::new(input, true).read_to_end(&mut v)
    };
    match r {
        Ok(n) => n,
        Err(_) => 0,
    }
}
