//! A program that can panic does not link, but the linker does not say who. This does: it links with the hole left
//! open and reads the callers out of the machine code.
use crate::{Error, run, tools};
use std::{collections::BTreeSet, path::Path, process::Command};

pub const HOLE: &str = "a_panic_can_be_reached_from_here";
/// `e` as it is, or, if the hole stopped the link, the functions that lead to it. `open`: links with the hole open.
pub fn panics(home: &Path, e: Error, open: impl FnOnce() -> Result<std::path::PathBuf, Error>) -> Error {
    match &e { Error::Command { why, .. } if why.contains(HOLE) => {} _ => return e }
    let asm = open().and_then(|p| run(Command::new(tools::llvm_tool(home, "llvm-objdump")?).args(["-d", "--demangle", "--no-show-raw-insn"]).arg(p)));
    match asm { Ok(a) => Error::Failed(format!("the program can panic, so it is not built. Who can:\n{}", callers(&a))), Err(_) => e }
}
fn callers(asm: &str) -> String {
    let named = |l: &str| Some(l.split_once('<')?.1.rsplit_once('>')?.0.to_owned());
    let names: Vec<String> = asm.lines().filter(|l| l.ends_with(">:") && !l.ends_with("<CODE>:")).filter_map(named).collect();
    // wasm calls by number, and the hole is its only import: number 0
    let called = |l: &str| match l.trim().rsplit_once("call") { Some((_, n)) if asm.contains("file format wasm") => names.get(n.trim().parse::<usize>().ok()?.checked_sub(1)?).cloned(), _ => named(l).filter(|n| !n.contains('+')) };
    let std = |n: &str| ["panic", "_failed", "_fail", "capacity_overflow", "handle_error", "handle_alloc_error"].iter().any(|w| n.contains(w));
    let (mut at, mut out) = (String::new(), BTreeSet::new());
    for l in asm.lines() {
        if l.ends_with(">:") { at = named(l).unwrap_or_default(); continue }
        if let Some(n) = called(l) && std(&n) && !std(&at) { out.insert(format!("  {at}\n      calls {n}")); }
    }
    out.into_iter().collect::<Vec<_>>().join("\n")
}
