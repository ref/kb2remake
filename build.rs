//! Puts the icon into the program for Windows. The linker there takes resources as a
//! .res file, and that is simple enough to be written here without a resource compiler.

use std::{env, fs, path::Path};

const ICO: &str = "assets/icon/kb2remake.ico";
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={ICO}");
    let target = |name: &str| env::var(format!("CARGO_CFG_TARGET_{name}")).unwrap_or_default();
    if target("OS") != "windows" || target("ENV") != "msvc" {
        return;
    }
    let file = Path::new(&env::var("OUT_DIR").unwrap()).join("icon.res");
    fs::write(&file, resources(&fs::read(ICO).unwrap())).unwrap();
    println!("cargo:rustc-link-arg-bins={}", file.display());
}

/// An .ico is a list of entries of 16 bytes and the pictures behind it. In a program
/// each picture is a resource, and the list names their numbers instead of places.
fn resources(ico: &[u8]) -> Vec<u8> {
    let number = |at: usize| u32::from_le_bytes(ico[at..at + 4].try_into().unwrap()) as usize;
    let count = u16::from_le_bytes([ico[4], ico[5]]);
    let mut out = Vec::new();
    add(&mut out, 0, 0, &[]);
    let mut group = ico[..6].to_vec();
    for n in 1..=count {
        let entry = 6 + 16 * (n as usize - 1);
        let (size, at) = (number(entry + 8), number(entry + 12));
        add(&mut out, RT_ICON, n, &ico[at..at + size]);
        group.extend(&ico[entry..entry + 12]);
        group.extend(n.to_le_bytes());
    }
    add(&mut out, RT_GROUP_ICON, 1, &group);
    out
}

fn add(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    // The sizes of the data and of this header.
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(32u32.to_le_bytes());
    for id in [kind, name] {
        out.extend(0xFFFFu16.to_le_bytes());
        out.extend(id.to_le_bytes());
    }
    // Versions, flags and the language: none.
    out.extend([0; 16]);
    out.extend(data);
    out.resize(out.len().next_multiple_of(4), 0);
}
