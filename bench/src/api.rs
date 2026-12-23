// Copyright 2026 The lzma-rust2-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// The call that the benchmark times, here with this port.

pub fn decode(lzma: bool, input: &[u8]) -> usize {
    let r = if lzma { lzma_rust2::decode_lzma(input, 4 << 20) } else { lzma_rust2::decode_xz(input, 4 << 20) };
    match r {
        Ok(v) => v.len(),
        Err(_) => 0,
    }
}
