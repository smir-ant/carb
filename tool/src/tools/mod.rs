//! `cargo carb fetch`: its curl brings the tools for Android; every other command reads what is there and names what is missing or not
//! the pinned one.
//!
//! Rust is not a row: whoever has carb has it, and cargo says so where it is too old (`rust-version`). What a build needs of it
//! besides, the library for another system and its linker, rustup adds to that same Rust.
//! An installed row carries a `.carb-tool` marker with the sha256 its archive was checked against.

mod lock;

use crate::{Error, RUST, cargos, folder, io_at, program, run, with_suffix, write};
use lock::Row;
use sha2::{Digest, Sha256};
use std::{fs::{self, File}, io::{ErrorKind, Read}, path::{Path, PathBuf}, process::Command, sync::OnceLock};

/// The list of what a build needs. Who needs more has a list of the same kind.
pub const LOCK: &str = include_str!("../../tools.lock");
const MARKER: &str = ".carb-tool";
/// What the tool takes from Rust itself: a disassembler (who can panic) and the linker for Android.
const LLVM_TOOLS: [&str; 2] = ["llvm-objdump", "rust-lld"];

fn rows(list: &str) -> Result<Vec<Row>, Error> { lock::parse(list.parse().map_err(|e| Error::Failed(format!("the list of tools: {e}")))?) }

/// Downloads (curl, https only), sha256-checks and unpacks every row of this host not installed yet, or only `only`.
/// A row without sha256 is downloaded and its hash printed, never installed.
pub fn fetch(list: &str, only: &[&str]) -> Result<(), Error> {
    let (rows, host, home) = (rows(list)?, lock::host()?, home()?);
    for name in only { lock::find(&rows, name, host)?; }
    let dl = home.join(".tools").join(".dl");
    fs::create_dir_all(&dl).map_err(io_at(&dl))?;
    // two at once would write into one file
    let gate = dl.join("gate");
    let gate = File::create(&gate).and_then(|f| f.lock().map(|()| f)).map_err(io_at(&gate))?;
    let mut open = Vec::new();
    for row in lock::for_host(&rows, host).filter(|r| only.is_empty() || only.contains(&r.name.as_str())) {
        let (Row { name, version, url, sha256: want, install, .. }, dest) = (row, home.join(&row.install));
        if marker(&dest).as_ref() == Some(want) { println!("ok       {name} {version}"); continue }
        let file = dl.join(row.file_name());
        if !file.is_file() { println!("download {url}"); download(url, &file)? }
        let got = sha256(&file)?;
        if want.is_empty() { println!("unpinned {name} {version} ({}): sha256 = \"{got}\"", row.host); open.push(name.clone()); continue }
        let good = got == *want;
        if good { bring(row, &file, &dest)? }
        fs::remove_file(&file).map_err(io_at(&file))?;
        if !good { return Err(another(name, &got, want)) }
        println!("fetched  {name} {version} -> {install}");
    }
    drop(gate);
    if open.is_empty() { Ok(()) } else { Err(unpinned(&open.join(", "))) }
}
fn unpinned(names: &str) -> Error { Error::Failed(format!("tools without sha256: {names} (write the printed values)")) }
fn another(name: &str, got: &str, want: &str) -> Error { Error::Failed(format!("`{name}`: sha256 {got}, its list says {want}")) }

/// Where `.tools` is: in the folder of carb, and a copy of it under `target` uses those of the one above it. A builder that has no
/// such folder has them beside what cargo keeps, for all projects of this person; and as some of the tools open nothing whose name
/// has a letter from beyond the language of the system, not under a name like that.
pub fn home() -> Result<PathBuf, Error> {
    if let Some(at) = folder() { return Ok(at.ancestors().find(|d| d.join(".tools").is_dir()).unwrap_or(at).to_owned()) }
    let near = cargos()?.join("carb");
    Ok(match std::env::var_os("ProgramData") { Some(all) if cfg!(windows) && !near.to_string_lossy().is_ascii() => Path::new(&all).join("carb"), _ => near })
}
/// Where a tool of a build is; one that is missing is brought first.
pub fn installed(name: &str) -> Result<PathBuf, Error> {
    match of(LOCK, name) { Err(Error::NotInstalled { .. }) => fetch(LOCK, &[name]).and_then(|()| of(LOCK, name)), r => r }
}
/// Where a tool of a build is, or will be: whoever only asks brings nothing.
pub fn place(name: &str) -> Result<PathBuf, Error> { match of(LOCK, name) { Err(Error::NotInstalled { path, .. }) => Ok(path), r => r } }
/// Where the tool `name` of that list is, if it is here and is the one the list means.
pub fn of(list: &str, name: &str) -> Result<PathBuf, Error> {
    let rows = rows(list)?;
    let Row { sha256: want, install, .. } = lock::find(&rows, name, lock::host()?)?;
    let dest = home()?.join(install);
    if want.is_empty() { return Err(unpinned(name)) }
    match marker(&dest) {
        None => Err(Error::NotInstalled { name: name.into(), path: dest }),
        Some(got) if got == *want => Ok(dest),
        Some(got) => Err(another(name, &got, want)),
    }
}
fn marker(dest: &Path) -> Option<String> { fs::read_to_string(dest.join(MARKER)).ok().map(|s| s.trim().to_owned()) }

/// Unpacks into `<install>.partial`, writes the marker, then renames: a half-done install is never seen.
fn bring(row: &Row, file: &Path, dest: &Path) -> Result<(), Error> {
    let tmp = with_suffix(dest, ".partial");
    for d in [&tmp, dest] { if let Err(e) = fs::remove_dir_all(d) && e.kind() != ErrorKind::NotFound { return Err(io_at(d)(e)) } }
    write(&tmp.join(MARKER), &row.sha256)?;
    if row.is_zip() {
        // the one of Windows, also where another `tar` that knows no zip comes first. What is in there stands in one folder, and
        // that is left out; a name that leads out of `tmp` is an error
        let tar = std::env::var_os("SystemRoot").map_or("tar".into(), |w| Path::new(&w).join("System32/tar.exe"));
        run(Command::new(tar).args(["--strip-components", "1", "-xf"]).arg(file).arg("-C").arg(&tmp))?;
    } else {
        let to = tmp.join(row.file_name());
        fs::copy(file, &to).map_err(io_at(&to))?;
    }
    fs::rename(&tmp, dest).map_err(io_at(dest))
}

/// curl (in Windows 10+ and every CI image): https only, redirects too; `<file>.part` renamed on success. A flaky network is
/// retried, and a `.part` left by a failed run is resumed by the next `fetch`; the sha256 after it makes a resumed file trusted.
fn download(url: &str, file: &Path) -> Result<(), Error> {
    if alone() { return Err(Error::Failed(format!("{url} is not here, and CARGO_NET_OFFLINE keeps us from bringing it"))) }
    let part = with_suffix(file, ".part");
    run(Command::new("curl").args(["--fail", "--location", "--proto", "=https", "--proto-redir", "=https", "--retry", "5", "--retry-all-errors", "--continue-at", "-"])
        .args(["--silent", "--show-error", "--output"]).arg(&part).arg(url))?;
    fs::rename(&part, file).map_err(io_at(file))
}

fn sha256(file: &Path) -> Result<String, Error> {
    let (mut f, mut h, mut buf) = (File::open(file).map_err(io_at(file))?, Sha256::new(), vec![0; 1 << 20]);
    loop { match f.read(&mut buf).map_err(io_at(file))? { 0 => return Ok(hex(h)), n => h.update(&buf[..n]) } }
}
fn hex(h: Sha256) -> String { h.finalize().iter().map(|b| format!("{b:02x}")).collect() }
/// One name for all of `parts` together.
pub fn name_of(parts: &[&[u8]]) -> String {
    let mut h = Sha256::new();
    for p in parts { h.update((p.len() as u64).to_le_bytes()); h.update(p) }
    hex(h)
}

/// The library of Rust for the system `target`, of the Rust that builds the project in `home`.
pub fn library(home: &Path, target: &str) -> Result<(), Error> { library_if(home, target, alone()) }
fn library_if(home: &Path, target: &str, alone: bool) -> Result<(), Error> {
    let at = run(Command::new("rustc").args(["--print", "target-libdir", "--target", target]).current_dir(home))?;
    if Path::new(at.trim()).is_dir() { Ok(()) } else { add(home, ["target", "add", target], alone) }
}
#[test]
fn a_missing_piece_of_rust_is_named() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR"));
    assert!(library_if(home, run(Command::new("rustc").args(["--print", "host-tuple"])).unwrap().trim(), true).is_ok());
    assert!(library_if(home, "sparcv9-sun-solaris", true).unwrap_err().to_string().contains("`rustup target add sparcv9-sun-solaris`"));
}
/// Who keeps cargo from the network means us as well.
fn alone() -> bool { std::env::var("CARGO_NET_OFFLINE").is_ok_and(|v| v == "true") }
fn add(home: &Path, words: [&str; 3], alone: bool) -> Result<(), Error> {
    let said = format!("rustup {}", words.join(" "));
    if alone { return Err(Error::Failed(format!("a piece of Rust is not here, and CARGO_NET_OFFLINE keeps us from bringing it: `{said}`"))) }
    println!("{said}");
    run(Command::new("rustup").args(words).current_dir(home)).map(|_| ())
}
/// Path of one of [`LLVM_TOOLS`], of the Rust that builds the project in `home`; it is asked where it lives once per run.
pub fn llvm_tool(home: &Path, name: &str) -> Result<PathBuf, Error> {
    static BIN: OnceLock<(PathBuf, PathBuf)> = OnceLock::new();
    if let Some((at, bin)) = BIN.get() && at == home { return Ok(program(bin, name)) }
    let bin = llvm_bin(home)?;
    let _first = BIN.set((home.to_owned(), bin.clone()));
    Ok(program(&bin, name))
}
/// Where [`LLVM_TOOLS`] are.
fn llvm_bin(home: &Path) -> Result<PathBuf, Error> {
    let rustc = |args: &[&str]| run(Command::new("rustc").args(args).current_dir(home));
    let host = rustc(&["--print", "host-tuple"])?;
    let bin = Path::new(rustc(&["--print", "sysroot"])?.trim()).join("lib/rustlib").join(host.trim()).join("bin");
    if !LLVM_TOOLS.iter().all(|t| program(&bin, t).is_file()) { add(home, ["component", "add", "llvm-tools"], alone())? }
    Ok(bin)
}
/// What to say besides when a build fails with a Rust that nobody has tried carb with; none, if it is an older one or the same.
pub fn untried(home: &Path) -> Option<String> {
    let is = run(Command::new("rustc").arg("--version").current_dir(home)).ok()?;
    let is = is.split(' ').nth(1)?;
    newer(is).then(|| format!("Rust is {is} here, and this carb was tried with {RUST} and older ones. If that is why: `rustup override set {RUST}` in the folder of the project"))
}
fn newer(is: &str) -> bool {
    let n = |s: &str| s.split(['.', '-']).map_while(|w| w.parse::<u32>().ok()).collect::<Vec<_>>();
    n(is) > n(RUST)
}
#[test]
fn a_newer_rust_is_known() { for (is, new) in [("1.99.0", false), (RUST, false), ("1.100.2", true), ("1.101.0-nightly", true), ("2.0.0", true)] { assert_eq!(newer(is), new, "{is}") } }

/// What Windows unpacks for us: the one folder on top is left out, no name leads out of the place, and a half-done one is not there.
#[cfg(all(test, windows))]
#[test]
fn an_archive_is_brought_whole_or_not_at_all() {
    use crate::pack::{self, Entry, Method::{Deflate, Store}};
    let dir = std::env::temp_dir().join(format!("carb-bring-{}", std::process::id()));
    let row = Row { name: "kit".into(), version: "1".into(), host: "any".into(), url: "https://a/kit.zip".into(), sha256: "that".into(), install: ".tools/kit-1".into() };
    let bring = |names: &[&str]| {
        let all = names.iter().enumerate().map(|(i, n)| Entry { name: (*n).into(), data: n.repeat(99).into(), method: if i % 2 == 0 { Deflate } else { Store } }).collect();
        let (file, dest) = (dir.join("kit.zip"), dir.join("in/kit-1"));
        write(&file, pack::write(all).unwrap()).unwrap();
        (bring(&row, &file, &dest), dest)
    };
    let (is, dest) = bring(&["top/a.txt", "top/in/b.txt"]);
    is.unwrap();
    assert_eq!((marker(&dest).as_deref(), crate::text(&dest.join("a.txt")).unwrap(), crate::text(&dest.join("in/b.txt")).unwrap()), (Some("that"), "top/a.txt".repeat(99), "top/in/b.txt".repeat(99)));
    let (is, dest) = bring(&["top/a.txt", "top/../../../out.txt"]);
    assert!(is.is_err() && !dest.exists() && !dir.join("out.txt").exists() && !dir.join("in/out.txt").exists());
    fs::remove_dir_all(&dir).unwrap();
}
