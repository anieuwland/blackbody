//! This module encodes and decodes IRG thermograms.
//!
//! ## IRG overview
//!
//! - A header of 128 bytes
//! - A grayscale image: width × height bytes, all u8
//! - A temperature frame: width × height × 2 bytes, parsed as u16
//! - Tail addendum, either:
//!   - Visible light image: JPEG bytes, size indicated by header
//!   - JSON metadata
//!
//! All multi-byte integers are little-endian.
//!
//! ## Variants
//!
//! Additionally, several variants  of the IRG format have been found that
//! require different processing. Specifically they differ in how to interpret
//! the file's tail and how to convert the raw temperature values to kelvin.
//! Helpfully, they also announce themselves using different magic bytes.
//!
//! | Magic   | Temp to kelvin function  | Tail addendum                     |
//! |---------|--------------------------|-----------------------------------|
//! | `CA AC` | `v / 16` or `v / 10`     | JPEG of `jpeg_length` bytes       |
//! | `BA AB` | `v / 10`                 | JPEG: all remaining bytes         |
//! | `B0 0B` | `v / 10`                 | JPEG: all remaining bytes         |
//! | `04 A0` | `v / 10`                 | JSON, e.g. `{"roi":[]}` — no JPEG |
//!
//! ## Header
//!
//! The header is a fixed 128-byte struct containing metadata about the
//! thermogram, such as its dimensions.

pub mod decode;
pub mod encode;
pub mod format;
pub mod thermogram;
