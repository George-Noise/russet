//! The multi-size .ico CONTAINER packer — pure `std`, no rendering, one
//! source of truth for the byte format. Two consumers mount the SAME file:
//! - `build.rs` via `#[path = "src/icon_ico.rs"] mod icon_ico;`
//!   packs the generated PNG ladder into the exe resource icon;
//! - `main.rs` via `#[cfg(test)] mod icon_ico;` so `src/tests.rs` pins the
//!   packer's byte layout — the app itself never touches icon bytes (egui
//!   decodes the PNG, the OS decodes the .ico), so inside the crate the
//!   module is test-only, and inside the build script it is the production
//!   path. The generated artifacts live in `OUT_DIR` under `target/` —
//!   never in the repository (owner request 2026-12-09).

/// Pack per-size PNG payloads into a multi-image .ico container.
///
/// Layout: a 6-byte header (reserved = 0, type = 1 = icon, the entry count),
/// one 16-byte directory entry per image, then the payloads back to back.
/// Entries run ascending by pixel size (a stable order keeps the bytes
/// reproducible; Windows picks the best fit by scanning the directory).
/// Every entry stays PNG-compressed truecolor (modern rc.exe accepts them,
/// the Windows shell reads them since Vista — no BMP fallback payload).
/// `size` is the entry's square pixel side; the directory's 1-byte
/// width/height fields store 256 as 0.
pub(crate) fn pack_ico(images: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let mut sorted: Vec<&(u32, Vec<u8>)> = images.iter().collect();
    sorted.sort_by_key(|(size, _)| *size);

    let mut ico = Vec::new();
    ico.extend_from_slice(&0u16.to_le_bytes()); // reserved
    ico.extend_from_slice(&1u16.to_le_bytes()); // 1 = icon, 2 = cursor
    ico.extend_from_slice(&(sorted.len() as u16).to_le_bytes());

    let mut offset = 6 + 16 * sorted.len();
    for (size, payload) in &sorted {
        let side = (*size % 256) as u8; // the width/height byte stores 256 as 0
        ico.extend_from_slice(&[side, side, 0, 0]); // width, height, palette, reserved
        ico.extend_from_slice(&1u16.to_le_bytes()); // color planes
        ico.extend_from_slice(&32u16.to_le_bytes()); // bits per pixel
        ico.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        ico.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += payload.len();
    }
    for (_, payload) in &sorted {
        ico.extend_from_slice(payload);
    }
    ico
}
