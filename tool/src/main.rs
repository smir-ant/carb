//! `cargo carb`: the words a person says to it.
use std::{path::{Path, PathBuf}, process::ExitCode};
use cargo_carb::{App, Error, android, help, io_at, linux, new, run, table, tools, web, windows};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut words: Vec<&str> = args.iter().map(String::as_str).collect();
    // cargo, which has found it by its name, says that name first
    if words.first() == Some(&"carb") { words.remove(0); }
    match go(&words) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => { eprintln!("{e}"); if let Error::Usage(_) = e { eprintln!("\n{}", help::short()) } ExitCode::FAILURE }
    }
}
fn go(words: &[&str]) -> Result<(), Error> {
    let Some((what, mut rest)) = words.split_first() else { print!("{}", help::short()); return Ok(()) };
    if *what == "fetch" { return tools::fetch(tools::LOCK, rest) }
    if ["help", "--help", "-h"].contains(what) { return match rest { [] => Ok(None), [w] => Ok(Some(*w)), _ => Err(Error::Usage("one word at a time".into())) }.and_then(|w| { print!("{}", help::help(&help::Book::here()?, w)?); Ok(()) }) }
    if *what == "new" { return match rest { [at] => new::new(Path::new(at)), _ => Err(Error::Usage("where to?".into())) } }
    if !["android", "web", "windows", "linux", "all"].contains(what) { return Err(Error::Usage(format!("`{what}`?"))) }
    let (mut name, mut fast, mut out, mut abi) = (None, None, None, android::ARM64);
    while let Some((w, more)) = rest.split_first() {
        rest = more;
        match *w {
            "--speed" => fast = Some(true),
            "--size" => fast = Some(false),
            "--out" if !rest.is_empty() => { out = Some(PathBuf::from(rest[0])); rest = &rest[1..] }
            "--x86" => abi = android::Abi { profile: abi.profile, ..android::X86 },
            "--profile" => abi.profile = true,
            w if !w.starts_with('-') && name.is_none() => name = Some(w.to_owned()),
            w => return Err(Error::Usage(format!("`{w}`?"))),
        }
    }
    let mut app = open(name)?;
    if let Some(f) = fast { app.fast = f }
    if let Some(o) = out { app.out = o }
    make(what, &app, abi).map_err(|e| match tools::untried(&app.home) { Some(s) => Error::Failed(format!("{e}\n{s}")), None => e })
}
fn make(what: &str, app: &App, abi: android::Abi) -> Result<(), Error> {
    let all = what == "all";
    if all || what == "android" {
        said(&android::apk(app, abi)?)?;
        match android::bundle(app, abi)? {
            Some(p) => said(&p)?,
            None if std::env::var_os(android::KEY).is_none() => println!("signed for trying out; for people, with a key of your own: `cargo carb help android`"),
            None if abi.profile => {}
            None if app.label.contains('\\') => println!("no `.aab` with it: Google Play would lose the `\\` in the name of the app"),
            None => println!("no `.aab` with it: Google Play takes one only by a key of the kind RSA, of 2048 bits or more"),
        }
    }
    if all || what == "web" { said(&web::page(app)?)? }
    if all || what == "windows" { said(&windows(app)?)? }
    if all || what == "linux" { said(&linux(app)?)? }
    Ok(())
}
/// The app of this name in the project we stand in; without a name the one whose folder we are in, or the only one.
fn open(name: Option<String>) -> Result<App, Error> {
    let here = std::env::current_dir().unwrap_or_default();
    let is = |d: &&Path| table(&d.join("Cargo.toml")).is_ok_and(|t| t.get("package").and_then(|p| p.get("metadata")?.get("carb")).is_some());
    let none = || Error::Usage("no app is here: a folder with a Cargo.toml that has [package.metadata.carb]".into());
    let all = run(std::process::Command::new("cargo").current_dir(&here).args(["locate-project", "--workspace", "--message-format", "plain"])).map_err(|_| none())?;
    let home = Path::new(all.trim()).parent().ok_or_else(none)?;
    let apps = cargo_carb::apps(home);
    let which = || Error::Usage(format!("which app: {}?", apps.iter().filter_map(|p| p.file_name()).map(|n| n.to_string_lossy()).collect::<Vec<_>>().join(", ")));
    let dir = match name {
        Some(n) => apps.iter().find(|p| p.file_name().is_some_and(|f| f == n.as_str())).cloned().ok_or_else(which)?,
        None => match here.ancestors().find(is) {
            Some(dir) => dir.to_owned(),
            None => match apps.as_slice() { [] => return Err(none()), [one] => one.clone(), _ => return Err(which()) },
        },
    };
    App::at(home.to_owned(), dir)
}
fn said(p: &Path) -> Result<(), Error> { println!("{} {} B", p.display(), std::fs::metadata(p).map_err(io_at(p))?.len()); Ok(()) }
