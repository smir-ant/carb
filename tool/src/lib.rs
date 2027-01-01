//! What `cargo carb` does: everything between the sources of an app and a file one can install or send. How an app is tried
//! is not known here.
pub mod android;
mod book;
mod dex;
mod elf;
pub mod help;
pub mod icon;
pub mod new;
pub mod pack;
pub mod tools;
pub mod web;
mod who;
use std::{collections::{BTreeMap, BTreeSet}, fmt, io, path::{Path, PathBuf}, process::Command};

#[derive(Debug)]
pub enum Error { /** what was asked is not understood: how it is asked is told */ Usage(String), Io { path: PathBuf, err: io::Error }, /** it can be brought */ NotInstalled { name: String, path: PathBuf }, Command { cmd: String, why: String }, Failed(String) }
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage(s) | Self::Failed(s) => write!(f, "{s}"),
            Self::Io { path, err } => write!(f, "{}: {err}", path.display()),
            Self::NotInstalled { name, path } => write!(f, "`{name}` is not at {} (`cargo carb fetch` brings it)", path.display()),
            Self::Command { cmd, why } => write!(f, "`{cmd}`: {why}"),
        }
    }
}
pub fn io_at(path: &Path) -> impl Fn(io::Error) -> Error + '_ { move |err| Error::Io { path: path.to_path_buf(), err } }
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf { let mut s = path.as_os_str().to_owned(); s.push(suffix); PathBuf::from(s) }
pub fn read(p: &Path) -> Result<Vec<u8>, Error> { std::fs::read(p).map_err(io_at(p)) }
pub fn text(p: &Path) -> Result<String, Error> { std::fs::read_to_string(p).map_err(io_at(p)) }
pub fn table(p: &Path) -> Result<toml::Table, Error> { text(p)?.parse().map_err(|e| Error::Failed(format!("{}: {e}", p.display()))) }
/// A program as this system calls it.
pub fn program(dir: &Path, name: &str) -> PathBuf { dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)) }
pub fn write(p: &Path, b: impl AsRef<[u8]>) -> Result<(), Error> {
    if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(io_at(d))? }
    std::fs::write(p, b).map_err(io_at(p))
}
/// Every file under `dir`, in order.
pub fn files(dir: &Path) -> Result<Vec<PathBuf>, Error> {
    let (mut out, mut stack) = (Vec::new(), vec![dir.to_path_buf()]);
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).map_err(io_at(&d))? { let p = e.map_err(io_at(&d))?.path(); if p.is_dir() { stack.push(p) } else { out.push(p) } }
    }
    out.sort();
    Ok(out)
}
/// What the program printed, or everything it said if it failed. Files in the folder where it is to stand it is told of from
/// there: the tools of Android open none whose full name has a letter from beyond the language of the system.
pub fn run(c: &mut Command) -> Result<String, Error> {
    let mut near = Command::new(c.get_program());
    if let Some(dir) = c.get_current_dir().map(Path::to_owned) {
        for (k, v) in c.get_envs() { if let Some(v) = v { near.env(k, v) } else { near.env_remove(k) }; }
        near.args(c.get_args().map(|a| Path::new(a).strip_prefix(&dir).ok().filter(|p| *p != Path::new("")).map_or(a, |p| p.as_os_str()))).current_dir(dir);
    }
    let c = if near.get_current_dir().is_some() { &mut near } else { c };
    let cmd = || std::iter::once(c.get_program()).chain(c.get_args()).map(|a| a.to_string_lossy()).collect::<Vec<_>>().join(" ");
    let cmd = cmd();
    let out = c.output().map_err(|e| Error::Command { cmd: cmd.clone(), why: e.to_string() })?;
    let s = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    if out.status.success() { Ok(s(&out.stdout)) } else { Err(Error::Command { cmd, why: format!("{}\n{}{}", out.status, s(&out.stdout), s(&out.stderr)) }) }
}

/// An app and what its `Cargo.toml` says about it.
pub struct App {
    pub name: String, pub dir: PathBuf, /** where cargo stands for it, with `target` and `dist` */ pub home: PathBuf, pub id: String, pub label: String, pub code: i64, pub version: String,
    /** by day and by night, before the program paints */ pub page: [String; 2],
    /** for speed, or the smallest file there is */ pub fast: bool, /** where the files go */ pub out: PathBuf,
    /** it writes, it keeps something, letters of a keyboard come to it: what the shells have for that goes with it, and else does not */ pub does: [(&'static str, bool); 3],
    /** what of the system it takes there */ pub android: Vec<Part>, pub web: Vec<Part>, /** where the two shells lie that are more than Rust: for Android and for a browser */ pub shells: [PathBuf; 2], /** what it says to its parts: `widget = { … }` */ said: toml::Table,
}
/// The words of `[package.metadata.carb]`, and what they are for. Besides them it has a table for each part that the app takes and that asks for one.
pub const WORDS: [(&str, &str); 8] = [
    ("id", "\"org.example.my_app\": the name of the app for the systems, for ever; the first line that begins with `id`"),
    ("label", "the name for people"), ("code", "1, 2, 3 …: a number that grows with every release"),
    ("page", "[\"#F4F5F8\", \"#15161A\"]: the colour of the window before the first frame, by day and by night, as `Role::Page` has it"),
    ("fonts", "{ TEXT = \"Roboto-Regular.ttf\" }: files in `fonts/`, each a face of that name for `Look`; letters that a person may type stand in `fonts/set.txt`"),
    ("language", "\"en\": of the files in `lang/`, the one for a person whose language is not there"),
    ("aim", "\"size\" or \"speed\"; without it the smallest file"), ("exact", "true: Android is asked to be on time to the second (`notice`), and Google Play asks why"),
];
/// A part of the system that an app has named among its dependencies: a crate with Java, a manifest and resources in `android/`,
/// and a script `web.js`. Only from here do they come into a package: who names none has nothing of any.
pub struct Part { /** as its crate is called */ pub is: String, pub dir: PathBuf }
impl Part {
    pub fn text(&self, name: &str) -> Result<String, Error> { let p = self.dir.join(name); if p.exists() { text(&p) } else { Ok(String::new()) } }
    pub fn java(&self) -> Result<Vec<PathBuf>, Error> { let d = self.dir.join("android"); if d.is_dir() { Ok(files(&d)?.into_iter().filter(|p| p.extension().is_some_and(|e| e == "java")).collect()) } else { Ok(Vec::new()) } }
    /// `torch` of `carb-torch`: so the function in its script is called.
    pub fn name(&self) -> &str { self.is.strip_prefix("carb-").unwrap_or(&self.is) }
}
/// What an app takes on a system, and where cargo has it: beside carb, in the project, or brought from elsewhere. The parts in
/// the order of their names, and the place of the crate `shell`.
fn takes(home: &Path, dir: &Path, target: &str, shell: &str) -> Result<(Vec<Part>, PathBuf), Error> {
    use serde_json::Value;
    let said = run(Command::new("cargo").current_dir(home).args(["metadata", "--format-version", "1", "--filter-platform", target]).args(ours(home).then_some("--locked")).arg("--manifest-path").arg(dir.join("Cargo.toml")))?;
    let another = || Error::Failed("cargo tells of a project in another way now: `takes` in the sources of `cargo-carb`".into());
    let all: Value = serde_json::from_str(&said).map_err(|_| another())?;
    // it tells of all apps of a workspace at once, and what one has named is there for every other: what this one has named says `named`
    let named = named(home, dir, target)?;
    let brings = |is: &Value, name: &str| {
        let (has, none) = (is["name"].as_str().zip(is["version"].as_str()).and_then(|(n, v)| named.get(&format!("{n} v{v}"))), BTreeSet::new());
        is["dependencies"].as_array().into_iter().flatten().filter(|d| d["name"] == name && d["kind"].is_null()).any(|d| d["optional"] != true || {
            let dep = d["rename"].as_str().unwrap_or(name);
            has.unwrap_or(&none).iter().any(|f| is["features"][f].as_array().into_iter().flatten().filter_map(Value::as_str).any(|w| w.strip_prefix("dep:") == Some(dep) || w.split_once('/').is_some_and(|w| w.0 == dep)))
        })
    };
    let find = |list: &Value, id: &str| list.as_array()?.iter().find(|p| p["id"] == id).cloned();
    let (mut parts, mut shells, mut seen) = (Vec::new(), None, BTreeSet::new());
    // with every crate: is it for the hands of the app? What a part has only on some system it calls for itself, and
    // then it calls nothing of the other that asks for Java
    let mut left = vec![(all["resolve"]["root"].as_str().ok_or_else(another)?.to_owned(), true)];
    while let Some((id, open)) = left.pop() {
        if !seen.insert((id.clone(), open)) { continue }
        let app = seen.len() == 1;
        let (is, node) = find(&all["packages"], &id).zip(find(&all["resolve"]["nodes"], &id)).ok_or_else(another)?;
        let (name, at) = is["name"].as_str().zip(is["manifest_path"].as_str().and_then(|p| Path::new(p).parent())).ok_or_else(another)?;
        if name == shell { shells = Some(at.to_owned()) }
        if open && !app && (at.join("android").is_dir() || at.join("web.js").is_file()) { parts.push(Part { is: name.to_owned(), dir: at.to_owned() }) }
        for d in node["deps"].as_array().into_iter().flatten() {
            let kinds: Vec<_> = d["dep_kinds"].as_array().into_iter().flatten().filter(|k| k["kind"].is_null()).collect();
            if let Some(id) = d["pkg"].as_str() && !kinds.is_empty() && find(&all["packages"], id).is_some_and(|p| p["name"].as_str().is_some_and(|n| brings(&is, n))) { left.push((id.to_owned(), open && (app || kinds.iter().any(|k| k["target"].is_null())))) }
        }
    }
    parts.sort_by(|a, b| a.is.cmp(&b.is));
    Ok((parts, shells.ok_or_else(|| Error::Failed(format!("{}: it does not stand on `carb`", dir.display())))?))
}

/// What cargo builds for one app, said by cargo itself: each crate, `carb-core v1.0.0`, with the words of `features` that the app, or
/// anything it takes, has named.
fn named(home: &Path, dir: &Path, target: &str) -> Result<BTreeMap<String, BTreeSet<String>>, Error> {
    let said = run(Command::new("cargo").current_dir(home).arg("tree").args(locked(home)).arg("--manifest-path").arg(dir.join("Cargo.toml")).args(["-e", "normal", "--target", target, "--prefix", "none", "-f", "{p} |{f},"]))?;
    let mut all: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (is, words) in said.lines().filter_map(|l| l.split_once(" |")) {
        // behind the version may stand where it lies
        all.entry(is.split(' ').take(2).collect::<Vec<_>>().join(" ")).or_default().extend(words.split(',').filter(|w| w.starts_with(|c: char| c.is_alphanumeric() || c == '_')).map(Into::into))
    }
    Ok(all)
}
/// What of the core goes with the app, whatever the system.
fn does(home: &Path, dir: &Path) -> Result<[(&'static str, bool); 3], Error> {
    let all = named(home, dir, "all")?;
    let (is, words) = all.iter().find_map(|(is, words)| Some((is.strip_prefix("carb-core v")?, words))).ok_or_else(|| Error::Failed(format!("{}: it does not stand on `carb`", dir.display())))?;
    same(is)?;
    Ok(["write", "keep", "keys"].map(|w| (w, words.contains(w))))
}
/// The shells and the one who packs them know each other by heart: a builder is for the carb of its own version.
fn same(is: &str) -> Result<(), Error> {
    if is == VERSION { return Ok(()) }
    Err(Error::Failed(format!("this project stands on carb {is}, and this is `cargo carb` {VERSION}. `cargo install cargo-carb --version {is}` brings the one for it; `cargo update` brings the project to a newer carb")))
}
#[test]
fn a_builder_knows_its_own_carb_only() { assert!(same(VERSION).is_ok()); assert!(same("0.9.0").is_err_and(|e| { let e = e.to_string(); e.contains(VERSION) && e.contains("--version 0.9.0") })) }
/// The pieces between `/*word*/` and `/*.*/` stay only in the page of an app that does that.
pub fn only(page: &str, does: &[(&str, bool)]) -> Result<String, Error> {
    let mut page = page.to_owned();
    for (word, is) in does {
        let open = format!("/*{word}*/");
        while let Some((before, after)) = page.split_once(&open) {
            let (inside, after) = after.split_once("/*.*/").ok_or_else(|| Error::Failed(format!("a piece `{open}` of the page has no end")))?;
            page = [before, if *is { inside } else { "" }, after].concat();
        }
    }
    if page.contains("/*.*/") { return Err(Error::Failed("a piece of the page ends and has not begun".into())) }
    Ok(page)
}
impl App {
    /// The one in this folder, called as its package is, of the project in `home`.
    pub fn at(home: PathBuf, dir: PathBuf) -> Result<App, Error> {
        let file = dir.join("Cargo.toml");
        let t = table(&file)?;
        let get = |path: &[&str]| path.iter().try_fold(t.get("package")?, |v, k| v.get(k)).cloned();
        let bad = |what: &str| Error::Failed(format!("{}: [package{what} is missing or of a wrong kind", file.display()));
        let string = |k: &str| get(&["metadata", "carb", k]).and_then(|v| v.as_str().map(str::to_owned)).ok_or_else(|| bad(&format!(".metadata.carb] {k}")));
        let page = get(&["metadata", "carb", "page"]).and_then(|v| v.as_array()?.iter().map(|v| v.as_str().map(str::to_owned)).collect::<Option<Vec<_>>>()?.try_into().ok()).ok_or_else(|| bad(".metadata.carb] page"))?;
        let fast = match get(&["metadata", "carb", "aim"]).as_ref().map(|v| v.as_str()) { None | Some(Some("size")) => false, Some(Some("speed")) => true, _ => return Err(bad(".metadata.carb] aim, \"size\" or \"speed\",")) };
        let ((android, droid), (web, page_of)) = (takes(&home, &dir, android::ARM64.target, "carb-android")?, takes(&home, &dir, web::TARGET, "carb-web")?);
        let parts = || android.iter().chain(&web);
        let said = get(&["metadata", "carb"]).and_then(|v| v.as_table().cloned()).unwrap_or_default();
        // a word that nobody hears is a mistake of the one who wrote it
        if let Some(k) = said.keys().find(|k| !WORDS.iter().any(|w| w.0 == *k) && !parts().any(|p| p.name() == **k)) { return Err(Error::Failed(format!("{}: [package.metadata.carb] `{k}` is no word of carb and no part that this app takes", file.display()))) }
        let id = string("id")?;
        // a program finds it by its first letters, with no one to read the file for it (`carb_desk::id`)
        if !text(&file)?.split("\nid = \"").nth(1).is_some_and(|s| s.starts_with(&format!("{id}\""))) { return Err(Error::Failed(format!("{}: the first line with an id is to be `id = \"{id}\"`, written just so", file.display()))) }
        // before anything is built of it, for whatever system
        for p in parts() { if p.text("android/manifest.xml")?.contains("{exact}") && !said.get("exact").is_some_and(toml::Value::is_bool) { return Err(Error::Failed(format!("{}: [package.metadata.carb] does not say `exact`: true, and what `carb-{}` shows later comes on the second \
            (Google Play then wants to hear that this is a clock, a timer or a calendar), or false, and Android may be late by three quarters of the wait", file.display(), p.name()))) } }
        Ok(App { name: get(&["name"]).and_then(|v| v.as_str().map(str::to_owned)).ok_or_else(|| bad("] name"))?, does: does(&home, &dir)?, android, web, shells: [droid, page_of], said, id, label: string("label")?, page, fast, out: home.join("dist"), home,
            code: get(&["metadata", "carb", "code"]).and_then(|v| v.as_integer()).ok_or_else(|| bad(".metadata.carb] code"))?,
            version: get(&["version"]).and_then(|v| v.as_str().map(str::to_owned)).ok_or_else(|| bad("] version"))?, dir })
    }
}
impl App {
    /// A file of a part with what this app says to it: `{cells.0}` is the first number of `widget = { cells = [2, 2] }` for the
    /// part `widget`, `{cells.0.dp}` is so many cells of a home screen in its units.
    pub fn say(&self, part: &Part, s: &str) -> Result<String, Error> {
        let (mut out, mut rest, name) = (String::new(), s, part.name());
        while let Some((before, after)) = rest.split_once('{') {
            let (key, after) = after.split_once('}').unwrap_or((after, ""));
            let mut words = key.split('.');
            let v = words.next().and_then(|k| self.said.get(name)?.get(k)?.get(words.next()?.parse::<usize>().ok()?)?.as_integer());
            let v = match (v, words.next()) { (Some(v), None) => v, (Some(v), Some("dp")) => 70 * v - 30, _ => return Err(Error::Failed(format!("{}: [package.metadata.carb] {name} does not say `{key}`", self.name))) };
            out += before;
            out += &v.to_string();
            rest = after;
        }
        Ok(out + rest)
    }
}
/// A text of the app in a page or a manifest: there a sign that is no letter may mean something.
pub fn signs(s: &str) -> String { s.chars().map(|c| if c.is_alphanumeric() || c == ' ' { c.to_string() } else { format!("&#{};", c as u32) }).collect() }
pub fn base64(b: &[u8]) -> String {
    const A: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let v = c.iter().chain([0, 0].iter()).take(3).fold(0u32, |v, b| v << 8 | *b as u32);
        for i in 0..4 { out.push(if i <= c.len() { A[(v >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }
    }
    out
}
#[test]
fn base64_pads() { assert_eq!([base64(b""), base64(b"f"), base64(b"fo"), base64(b"foo"), base64(b"foob")], ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]) }
/// Carb itself lies in there, or a copy of it.
pub fn ours(home: &Path) -> bool { home.join("crates/carb/Cargo.toml").is_file() }
/// Ours is built from what lies here and from nothing newer. What a project of somebody else stands on is theirs.
fn locked(home: &Path) -> &'static [&'static str] { if ours(home) { &["--locked", "--offline"] } else { &[] } }
/// The carb that this builder is for.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The Rust that all of carb is tried with. One as old as `rust-version` is enough; with a newer one nobody has tried it yet.
pub const RUST: &str = "1.100.1";
/// Where cargo has what is its own, and what it has brought.
pub fn cargos() -> Result<PathBuf, Error> { std::env::var("CARGO_HOME").map(PathBuf::from).or_else(|_| std::env::home_dir().map(|h| h.join(".cargo")).ok_or(())).map_err(|()| Error::Failed("no home directory".into())) }
/// The folder of carb in which this builder was made; none, if cargo has brought it by itself (`cargo install cargo-carb`): what
/// cargo keeps of the sources it throws away again.
pub fn folder() -> Option<&'static Path> {
    let at = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?;
    (ours(at) && cargos().is_ok_and(|c| !at.starts_with(c))).then_some(at)
}
/// A `Cargo.toml` that names crates of carb by a path, as a project has it that takes them from where this builder is from: out of
/// the folder of carb, or by their version.
pub fn from(toml: &str) -> String {
    toml.lines().map(|l| match l.split_once("path = \"").and_then(|(before, l)| { let (path, after) = l.split_once('"')?; Some((before, path.rsplit_once("crates/")?.1, after)) }) {
        Some((before, name, after)) => match folder() {
            Some(at) => format!("{before}path = \"{}/crates/{name}\"{after}\n", slashes(at)),
            None => format!("{before}version = \"{VERSION}\"{after}\n").replace(&format!("{{ version = \"{VERSION}\" }}"), &format!("\"{VERSION}\"")),
        },
        None => format!("{l}\n"),
    }).collect()
}
/// The apps of a workspace that has several, in the order of their names: `apps`, and those to learn from in `examples`.
pub fn apps(home: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = ["apps", "examples"].iter().filter_map(|d| std::fs::read_dir(home.join(d)).ok()).flatten().flatten().map(|e| e.path()).filter(|p| p.join("Cargo.toml").is_file()).collect();
    all.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
    all
}
pub fn slashes(p: &Path) -> String { p.display().to_string().replace('\\', "/") }
/// What it builds is looked for in `target`, wherever this person's cargo is told to put things.
pub fn cargo(home: &Path, target: &Path, word: &str) -> Command {
    let mut c = Command::new("cargo");
    c.current_dir(home).arg(word).args(locked(home)).arg("--target-dir").arg(target);
    c
}
/// Where an app is built. For speed it is beside: both have one name, and whoever builds them at once would take one for the other.
fn target(app: &App) -> PathBuf { app.home.join(if app.fast { "target/speed" } else { "target" }) }
/// How every app is built, in the words of a command, so that no project need know: small everywhere, and fast in the loops that
/// touch pixels. No way back from a panic: one does not even link.
pub const RELEASE: [&str; 5] = ["opt-level=\"z\"", "lto=\"fat\"", "codegen-units=1", "panic=\"abort\"", "package.carb-kernels.opt-level=3"];
pub fn release() -> impl Iterator<Item = String> { RELEASE.iter().flat_map(|w| ["--config".to_owned(), format!("profile.release.{w}")]) }
/// Where speed is not worth more, the compiler is told of any system: the pieces of a function lie so that one goes on in the
/// next, where that saves a jump; and the commands of a loop stay in it, if it is they and not the program that would come out.
/// Such a word may only leave out a step that is there for speed, or ask for one that every program built for speed has: an app
/// is the same without any of them, only heavier, and so it is if a later compiler does not know one (it says so, and the word
/// goes). And only words for its last half, where commands are written. What the first half understands is how it proves that nothing
/// panics: `-enable-gvn-memdep=false` packs 0.5 % better, and then an honest `chunks` is no longer proven (2026-12-28).
pub const SMALL: [&str; 2] = ["-Cllvm-args=-apply-ext-tsp-for-size", "-Cllvm-args=-disable-machine-licm"];
/// Cargo, about to build what ships of `app` for `target`, warnings being errors.
fn built(app: &App, word: &str, target: &str, mut flags: Vec<String>) -> Result<Command, Error> {
    tools::library(&app.home, target)?;
    flags.push("-Dwarnings".into());
    if !app.fast { flags.extend(SMALL.map(Into::into)) }
    let mut c = cargo(&app.home, &self::target(app), word);
    c.env("CARGO_ENCODED_RUSTFLAGS", flags.join("\u{1f}")).args(["--release", "--target", target, "-p", &app.name]).args(release());
    if app.fast { c.args(["--config", "profile.release.opt-level=3"]); }
    Ok(c)
}
/// Builds the library of `app` for `target`, and gives the file.
pub fn library(app: &App, target: &str, flags: &[String]) -> Result<PathBuf, Error> {
    let mut all = flags.to_vec();
    // no path of this machine in what ships
    all.extend([(app.shells[0].parent().unwrap_or(&app.home), "o"), (&app.home, "a"), (&cargos()?, "c")].map(|(at, is)| format!("--remap-path-prefix={}=/{is}", at.display())));
    run(built(app, "rustc", target, all)?.args(["--lib", "--crate-type", "cdylib"]))?;
    let dir = self::target(app).join(target).join("release");
    // Rust has no `-` in the name of a library
    let name = app.name.replace('-', "_");
    Ok(dir.join(if target.starts_with("wasm") { format!("{name}.wasm") } else { format!("lib{name}.so") }))
}
/// Linked by Rust's own linker: neither a C library nor the kit of the system is needed. On a computer that has them the
/// linker would take pieces of theirs along, and the file would depend on where it is made: `/nodefaultlib` forbids it.
pub fn exe(app: &App) -> Result<PathBuf, Error> {
    let target = "x86_64-pc-windows-msvc";
    let icon = app.home.join("target/carb").join(format!("{}.res", app.name));
    write(&icon, icon::windows(app)?)?;
    let link = |more: &[&str]| {
        run(built(app, "build", target, ["-Clinker=rust-lld", "-Clink-arg=/nodefaultlib", &format!("-Clink-arg={}", icon.display())].iter().chain(more).map(ToString::to_string).collect())?.args(["--bin", &app.name]))?;
        Ok(self::target(app).join(target).join("release").join(format!("{}.exe", app.name)))
    };
    link(&[]).map_err(|e| who::panics(&app.home, e, || link(&["-Clink-arg=/force:unresolved", "-Clink-arg=/debug:symtab"])))
}
pub fn windows(app: &App) -> Result<PathBuf, Error> {
    let to = app.out.join(format!("{}.exe", app.name));
    write(&to, read(&exe(app)?)?)?;
    Ok(to)
}
/// For Linux nothing but Rust itself is needed: its linker, and in place of a library of C the one it brings along.
pub const LINUX: &str = "x86_64-unknown-linux-musl";
pub const BY_RUST: [&str; 2] = ["-Clinker=rust-lld", "-Clinker-flavor=ld.lld"];
/// By the same linker, with the few functions of C that Rust itself brings for Linux. Nothing is looked for on the computer it
/// runs on, so one file is for every Linux there is.
pub fn elf(app: &App) -> Result<PathBuf, Error> {
    let target = LINUX;
    let link = |closed: bool| {
        let more = "-Clink-args=--gc-sections -znow -zrelro --hash-style=gnu --pack-dyn-relocs=relr --no-eh-frame-hdr --build-id=none --icf=all";
        let mut flags = BY_RUST.map(String::from).to_vec();
        if closed { flags.push("-Cstrip=symbols".into()) }
        flags.extend(["-Cforce-unwind-tables=no".into(), more.into(), format!("-Clink-arg=-T{}", app.shells[0].join("discard.ld").display())]);
        // a list of its sections no system needs to run it; who looks for a panic does
        flags.push(if closed { "-Clink-arg=-znosectionheader" } else { "-Clink-arg=--unresolved-symbols=ignore-all" }.into());
        run(built(app, "build", target, flags)?.args(["--bin", &app.name]))?;
        Ok(self::target(app).join(target).join("release").join(&app.name))
    };
    link(true).map_err(|e| who::panics(&app.home, e, || link(false)))
}
pub fn linux(app: &App) -> Result<PathBuf, Error> {
    let to = app.out.join(format!("{}-linux", app.name));
    write(&to, read(&elf(app)?)?)?;
    Ok(to)
}
/// The apps read their files without anything foreign (`carb_bake::toml`), and here is somebody else who reads the same.
#[test]
fn toml_is_read_as_others_read_it() {
    use carb_bake::toml::{Table, Value};
    fn same(a: &Table, b: &toml::Table) -> bool {
        // a list of tables is told apart by its place
        let a: Vec<_> = a.iter().filter(|e| !e.key.starts_with('[')).collect();
        let b: Vec<_> = b.iter().filter(|(_, v)| !v.as_array().is_some_and(|l| l.iter().any(|v| v.is_table()))).collect();
        a.len() == b.len() && a.iter().all(|e| b.iter().any(|(k, v)| **k == e.key && match (&e.value, v) { (Value::Text(a), toml::Value::String(b)) => a == b, (Value::Table(a), toml::Value::Table(b)) => same(a, b), (Value::Other, v) => !v.is_str() && !v.is_table(), _ => false }))
    }
    // of a number or a date only that it is there
    fn other(t: &Table) -> bool { t.iter().any(|e| match &e.value { Value::Other => true, Value::Table(t) => other(t), Value::Text(_) => false }) }
    let one = |s: &str| match (carb_bake::toml::read(s), s.parse::<toml::Table>()) { (Ok(a), Ok(b)) => assert!(same(&a, &b), "{s}\n{a:?}\n{b:?}"), (Err(_), Err(_)) => {} (Ok(a), Err(_)) if other(&a) => {} (a, b) => panic!("{s:?}\n{a:?}\n{b:?}") };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    for dir in ["examples", "crates", "tool"] { for f in files(&root.join(dir)).unwrap() { if f.extension().is_some_and(|e| e == "toml") { let s = text(&f).unwrap(); assert!(carb_bake::toml::read(&s).is_ok(), "{}", f.display()); one(&s) } } }
    one(&text(&root.join("Cargo.lock")).unwrap());
    // words, signs and texts one after another as chance has them
    let words = ["a", "b", "c", "a-b", "\"a\"", "'b c'", " ", " ", "=", " = ", "=", "\n", "\n", "\r\n", "\n", ".", ",", "{", "}", "[", "]", "# x\n", "\"x y\"", "\"\\n\\u0416\\\"\"", "'\\q'", "\"\"\"\nx\"\ny\"\"\"", "'''z\n'''", "\"\"\"a \\\n  b\"\"\"\"", "7", "1.5", "true", "\"ё\"", "\"", "a = \"1\"\n", "b = { a = \"2\", c = '3' }\n", "[a]\n", "[a.b]\n"];
    let (mut n, mut good) = (7u64, 0);
    for _ in 0..200_000 {
        let mut s = String::new();
        for _ in 0..1 + n % 13 { n = n.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(9); s += words[(n >> 33) as usize % words.len()] }
        good += s.parse::<toml::Table>().is_ok() as u32;
        one(&s)
    }
    assert!(good > 5000, "{good}")
}
/// A page has the pieces of what the app does, and no others; one that is not closed is found before anybody opens the page.
#[test]
fn a_page_has_only_what_the_app_does() {
    let page = "a/*write*/b/*.*/c/*keep*/d/*.*/e";
    for (does, want) in [([true, true], "abcde"), ([true, false], "abce"), ([false, true], "acde"), ([false, false], "ace")] { assert_eq!(only(page, &[("write", does[0]), ("keep", does[1])]).ok().as_deref(), Some(want)); }
    for bad in ["a/*write*/b", "a/*.*/b", "/*other*/b/*.*/"] { assert!(only(bad, &[("write", true), ("keep", true)]).is_err(), "{bad}") }
}
