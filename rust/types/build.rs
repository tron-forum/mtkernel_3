//! Turn `config/config.h` and `config/config_func.h` into Rust.
//!
//! While the kernel is partly C, those headers are the one place the options
//! are set. Every switch that is on becomes a `cfg` flag, named in lower case.
//! This reads only the simple forms the two headers use, and stops at any other.
//!
//! `TRS_CONFIG_H` names a replacement for `config.h`, for test variants.

use std::collections::BTreeMap;
use std::env;
use std::fmt::Write;
use std::path::{Path, PathBuf};

type Defines = BTreeMap<String, Option<i64>>;

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../config");
    let config = env::var_os("TRS_CONFIG_H").map_or_else(|| root.join("config.h"), PathBuf::from);
    println!("cargo:rerun-if-env-changed=TRS_CONFIG_H");

    let mut defines = Defines::new();
    // The board follows from the processor while each has one board
    let board = match env::var("CARGO_CFG_TARGET_ARCH").unwrap().as_str() {
        "arm" => Some("_IOTE_STM32L4_"),
        "riscv32" => Some("_IOTE_ESP32C6_"),
        _ => None,
    };
    if let Some(board) = board {
        defines.insert(board.into(), None);
    }
    read(&config, &mut defines);
    read(&root.join("config_func.h"), &mut defines);

    // Every name the headers can test must be declared to the compiler
    let mut out = String::new();
    let (mut known, mut on) = (Vec::new(), Vec::new());
    for (name, value) in &defines {
        if name.starts_with('_') {
            continue;
        }
        let flag = name.to_lowercase();
        if name.starts_with("USE_") || name.starts_with("CHK_") {
            println!("cargo:rustc-check-cfg=cfg({flag})");
            known.push(flag.clone());
            if *value != Some(0) {
                println!("cargo:rustc-cfg={flag}");
                on.push(flag);
            }
        }
        if let Some(value) = value {
            writeln!(out, "pub const {name}: i32 = {value};").unwrap();
        }
    }
    // Read as DEP_TRS_CONFIG_KNOWN and DEP_TRS_CONFIG_ON
    println!("cargo:known={}", known.join(","));
    println!("cargo:on={}", on.join(","));
    let path = PathBuf::from(env::var("OUT_DIR").unwrap()).join("config.rs");
    std::fs::write(path, out).unwrap();
}

fn read(path: &Path, defines: &mut Defines) {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let text = without_comments(&String::from_utf8_lossy(&text));
    // For each open #if: whether its current branch is compiled
    let mut open: Vec<bool> = Vec::new();

    for line in text.lines() {
        let Some(directive) = line.trim().strip_prefix('#') else {
            continue;
        };
        let (word, rest) = directive
            .trim()
            .split_once(char::is_whitespace)
            .unwrap_or((directive.trim(), ""));
        let rest = rest.trim();
        let live = open.iter().all(|&b| b);
        match word {
            "ifdef" => open.push(defines.contains_key(rest)),
            "ifndef" => open.push(!defines.contains_key(rest)),
            "if" => open.push(defines.get(rest).copied().flatten().unwrap_or(0) != 0),
            "else" => {
                let branch = open.pop().expect("#else without #if");
                open.push(!branch);
            }
            "endif" => {
                open.pop().expect("#endif without #if");
            }
            "define" if live => {
                let (name, value) = rest.split_once(char::is_whitespace).unwrap_or((rest, ""));
                let value = value.trim();
                let value = (!value.is_empty()).then(|| {
                    number(value).unwrap_or_else(|| panic!("cannot read `#define {rest}`"))
                });
                defines.insert(name.into(), value);
            }
            "define" | "include" => {}
            _ => panic!("{}: cannot read `#{word}`", path.display()),
        }
    }
}

/// An integer, possibly negative, in parentheses, or a product.
fn number(text: &str) -> Option<i64> {
    let text = text.trim();
    let text = text
        .strip_prefix('(')
        .and_then(|t| t.strip_suffix(')'))
        .unwrap_or(text);
    text.split('*')
        .map(|part| part.trim().parse::<i64>().ok())
        .product()
}

fn without_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        out.push_str(&rest[..start]);
        rest = rest[start..]
            .find("*/")
            .map_or("", |end| &rest[start + end + 2..]);
    }
    out.push_str(rest);
    out.lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}
