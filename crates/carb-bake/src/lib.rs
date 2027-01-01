//! What an app is made of besides its code: letters out of its fonts and words out of `lang/`. Cargo makes them before each build
//! (`build.rs` of the app: `fn main() { carb_bake::app() }`), so nobody has to think of it, and nothing old is ever built.
#![forbid(unsafe_code)]
pub mod font;
pub mod lang;
pub mod toml;
use std::{env, fs, path::{Path, PathBuf}};
use toml::{Table, Value};

/// Letters and words for the app whose `build.rs` this is. What is wrong is said with its file and its line, all of it at once.
pub fn app() {
    let at = |k: &str| env::var_os(k).map(PathBuf::from).unwrap_or_default();
    let (dir, out) = (at("CARGO_MANIFEST_DIR"), at("OUT_DIR"));
    let made = make(&dir, &mut |p| println!("cargo::rerun-if-changed={}", p.display()));
    for (name, s) in made.unwrap_or_else(|bad| { for b in bad { println!("cargo::error={b}") } Vec::new() }) {
        if let Err(e) = fs::write(out.join(name), s) { println!("cargo::error={name}: {e}") }
    }
}
/// The files that `carb::font!` and `carb::words::words!` bring into the app. `seen`: all that they are made of.
pub fn make(dir: &Path, seen: &mut dyn FnMut(&Path)) -> Result<Vec<(&'static str, String)>, Vec<String>> {
    let file = dir.join("Cargo.toml");
    seen(&file);
    let all = toml::read(&text(&file).map_err(|e| vec![e])?).map_err(|(line, e)| vec![format!("Cargo.toml:{line}: {e}")])?;
    let carb = toml::table(&all, &["package", "metadata", "carb"]);
    let mut files = Vec::new();
    let mut words = String::new();
    if dir.join("lang").is_dir() {
        seen(&dir.join("lang"));
        let first = match toml::get(carb, "language") { Some(Value::Text(s)) => Some(s.as_str()), None => None, _ => return Err(vec!["Cargo.toml: `language` is to be the name of a file in `lang/`: \"ru\"".into()]) };
        let (rust, letters) = lang::bake(&dir.join("lang"), first)?;
        words = letters;
        files.push(("say.rs", rust));
    }
    files.push(("font.rs", font::bake(dir, carb, &all, &words, seen).map_err(|e| vec![e])?));
    Ok(files)
}
pub(crate) fn text(p: &Path) -> Result<String, String> { fs::read_to_string(p).map(|s| s.trim_start_matches('\u{feff}').to_owned()).map_err(|e| format!("{}: {e}", p.display())) }
/// Every file in there, always in the same order.
pub(crate) fn files(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let bad = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut all = Vec::new();
    let mut here = fs::read_dir(dir).map_err(bad)?.collect::<Result<Vec<_>, _>>().map_err(bad)?;
    here.sort_by_key(|e| e.file_name());
    for e in here { if e.path().is_dir() { all.extend(files(&e.path())?) } else { all.push(e.path()) } }
    Ok(all)
}
/// The folders of other crates of the author that the app stands on: what they write is on its screen too. What carb writes by
/// itself, `font::CARB` has.
pub(crate) fn beside(dir: &Path, t: &Table, all: &mut Vec<PathBuf>) -> Result<(), String> {
    for d in toml::table(t, &["dependencies"]) {
        let Value::Table(d) = &d.value else { continue };
        let Some(Value::Text(p)) = toml::get(d, "path") else { continue };
        let to = dir.join(p);
        let file = to.join("Cargo.toml");
        let its = toml::read(&text(&file)?).map_err(|(line, e)| format!("{}:{line}: {e}", file.display()))?;
        let is_carb = matches!(toml::get(toml::table(&its, &["package"]), "name"), Some(Value::Text(n)) if n == "carb" || n.starts_with("carb-"));
        if !is_carb && !all.contains(&to) { all.push(to.clone()); beside(&to, &its, all)? }
    }
    Ok(())
}
