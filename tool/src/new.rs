//! `cargo carb new`: a project with a first app in it.
use crate::{Error, folder, from, io_at, ours, run, slashes, write};
use std::{path::Path, process::Command};

macro_rules! files { ($($to:literal $from:literal)*) => { &[$(($to, include_bytes!(concat!("../new/", $from)))),*] } }
/// All that it begins with; the texts have the names of the app in them. (A folder with a `Cargo.toml` cargo takes for a package of its own.)
const FILES: &[(&str, &[u8])] = files! { "AGENTS.md" "AGENTS.md" "Cargo.toml" "app.toml" "build.rs" "build.rs" "icon.svg" "icon.svg" "src/lib.rs" "src/lib.rs" "src/main.rs" "src/main.rs" "tests/laws.rs" "tests/laws.rs"
    "fonts/LICENSE-Roboto.txt" "fonts/LICENSE-Roboto.txt" "fonts/Roboto-Bold.ttf" "fonts/Roboto-Bold.ttf" "fonts/Roboto-Regular.ttf" "fonts/Roboto-Regular.ttf" };
/// The app itself, as `cargo carb help app` shows it.
pub const APP: &str = include_str!("../new/src/lib.rs");

pub fn new(at: &Path) -> Result<(), Error> {
    let at = std::path::absolute(at).map_err(io_at(at))?;
    // cargo would read our own words there as well
    if at.ancestors().any(ours) { return Err(Error::Failed(format!("{}: carb itself lies there; a project of your own has a place of its own", at.display()))) }
    if std::fs::read_dir(&at).is_ok_and(|mut d| d.next().is_some()) { return Err(Error::Failed(format!("{}: something is there already", at.display()))) }
    // the name of a crate: small letters, numbers and `-`
    let name: String = at.file_name().unwrap_or_default().to_string_lossy().to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    let name = name.split('-').filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-");
    let name = if name.starts_with(|c: char| c.is_ascii_alphabetic()) { name } else { format!("app-{name}").trim_end_matches('-').to_owned() };
    let lib = name.replace('-', "_");
    for (to, b) in FILES {
        let said = std::str::from_utf8(b).map(|s| s.replace("{name}", &name).replace("{lib}", &lib).replace("{id}", &format!("org.example.{lib}")));
        match said { Ok(s) => write(&at.join(to), if *to == "Cargo.toml" { from(&s) } else { s })?, Err(_) => write(&at.join(to), b)? }
    }
    // begun out of a folder of carb, it is built by the builder that lies there
    if let Some(carb) = folder() { write(&at.join(".cargo/config.toml"), format!("[alias]\ncarb = [\"run\", \"--quiet\", \"--manifest-path\", \"{}/tool/Cargo.toml\", \"--\"]\n", slashes(carb)))? }
    write(&at.join(".gitignore"), "/target\n/dist\n")?;
    let mut lock = Command::new("cargo");
    lock.current_dir(&at).arg("generate-lockfile");
    if folder().is_some() { lock.arg("--offline"); }
    run(&mut lock)?;
    println!("{}\n  cargo run          opens it here\n  cargo test         holds it to the laws of carb\n  cargo carb all     makes the files to install or send\n  cargo carb help    tells what there is", at.display());
    Ok(())
}
/// Nothing that lies in `new` is left behind.
#[test]
fn a_project_begins_with_all_there_is() {
    let tool = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut there: Vec<String> = crate::files(&tool.join("new")).unwrap().iter().map(|f| slashes(f.strip_prefix(tool.join("new")).unwrap()).replace("app.toml", "Cargo.toml")).collect();
    let mut goes: Vec<&str> = FILES.iter().map(|f| f.0).collect();
    there.sort();
    goes.sort_unstable();
    assert_eq!(there, goes);
}
/// The same line for one who works beside the folder of carb, and for one whom cargo has brought it.
#[test]
fn a_crate_is_named_from_where_it_is() {
    let at = slashes(folder().unwrap());
    assert_eq!(from("[dependencies]\ncarb = { path = \"../../crates/carb\", features = [\"own\"] }\nmine = { path = \"mine\" }"), format!("[dependencies]\ncarb = {{ path = \"{at}/crates/carb\", features = [\"own\"] }}\nmine = {{ path = \"mine\" }}\n"));
}
