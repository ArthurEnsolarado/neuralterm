//! Puts the icon inside the Windows executable.
//!
//! The linker takes a compiled resource (`.res`) file. Its format is simple enough
//! to write here, which avoids a build dependency or a resource compiler.

use std::path::PathBuf;

const ICON: &str = "assets/neuralterm.ico";
const TYPE_ICON: u16 = 3;
const TYPE_ICON_GROUP: u16 = 14;
const ENGLISH: u16 = 0x0409;

fn main() {
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-changed=build.rs");
    let target = |name: &str| std::env::var(name).unwrap_or_default();
    if target("CARGO_CFG_TARGET_OS") != "windows" || target("CARGO_CFG_TARGET_ENV") != "msvc" {
        return;
    }

    let ico = std::fs::read(ICON).expect("the icon file is part of the project");
    let out = PathBuf::from(target("OUT_DIR")).join("icon.res");
    std::fs::write(&out, resources(&ico)).expect("the build folder is writable");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from(u16_at(bytes, at)) | u32::from(u16_at(bytes, at + 2)) << 16
}

/// One resource: a header followed by its data, padded to four bytes.
fn push(res: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    res.extend((data.len() as u32).to_le_bytes());
    res.extend(32u32.to_le_bytes());
    for ordinal in [0xffff, kind, 0xffff, name] {
        res.extend(u16::to_le_bytes(ordinal));
    }
    res.extend(0u32.to_le_bytes()); // data version
    res.extend(0x1030u16.to_le_bytes()); // movable, pure, discardable
    res.extend(ENGLISH.to_le_bytes());
    res.extend([0; 8]); // version and characteristics
    res.extend(data);
    res.resize(res.len().next_multiple_of(4), 0);
}

/// Turns an `.ico` file into the images and the group that lists them.
fn resources(ico: &[u8]) -> Vec<u8> {
    // Every `.res` file starts with an empty resource.
    let mut res = vec![0, 0, 0, 0, 32, 0, 0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0];
    res.resize(32, 0);

    let count = u16_at(ico, 4);
    let mut group = ico[..6].to_vec();
    for index in 0..count {
        let entry = 6 + usize::from(index) * 16;
        let size = u32_at(ico, entry + 8) as usize;
        let start = u32_at(ico, entry + 12) as usize;
        let id = index + 1;
        push(&mut res, TYPE_ICON, id, &ico[start..start + size]);
        // The group entry is the file entry with an id in place of the offset.
        group.extend(&ico[entry..entry + 12]);
        group.extend(id.to_le_bytes());
    }
    push(&mut res, TYPE_ICON_GROUP, 1, &group);
    res
}
