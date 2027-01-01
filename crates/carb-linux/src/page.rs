//! A desktop has the name of a program, its picture and how it is started from a page about it in the folder of this person, and
//! from nowhere else: a file for Linux has no place for a picture. So every program of ours lays that page there.
use crate::{home, sys, utf8};
use alloc::{string::String, vec::Vec};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
use carb::{Art, Grow, Last, Once, one};

static APP: Once<([&'static str; 2], &'static Art)> = Once::new();
/// Its name and its id.
pub fn app() -> [&'static str; 2] { APP.get().map(|a| a.0).unwrap_or_default() }
/// The same, and its picture.
#[cfg(feature = "stays")] pub(crate) fn whose() -> Option<([&'static str; 2], &'static Art)> { APP.get().copied() }
/// Its picture.
#[cfg(feature = "stays")] pub fn picture() -> Option<&'static Art> { APP.get().map(|a| a.1) }
pub(crate) fn is(app: [&'static str; 2], icon: &'static Art) { APP.set((app, icon)) }
/// The file of this program. A newer one may lie in its place by now, and is as good.
pub fn exe() -> String { let p = sys::leads(c"/proc/self/exe"); utf8(p.strip_suffix(b" (deleted)").unwrap_or(&p)) }
/// The file with the picture of the app.
fn icon() -> String { let mut p = utf8(&crate::folder(app()[1]).unwrap_or_default()); p.add("/icon.svg"); p }
/// The first lines of a page about this program, as a desktop reads it. No menu shows it.
fn page() -> String { one(&["[Desktop Entry]\nType=Application\nNoDisplay=true\nName=", app()[0], "\nIcon=", &icon(), "\nTryExec=", &exe(), "\n"]) }
/// The line that says how the program is started, with this word.
fn starts(s: &mut String, word: &str) {
    s.add("Exec=\"");
    for c in exe().chars() { match c { '\\' => { s.add("\\\\\\\\"); } '"' | '`' | '$' => { s.add("\\\\"); s.add(c); } '%' => { s.add("%%"); } _ => { s.add(c); } } }
    for t in ["\" ", word, "\n"] { s.add(t); }
}
/// The place of the page, and what is there. `None`: such a page has come with a package, or the person has made one: that one
/// counts, and nothing is written.
fn ours() -> Option<(Vec<u8>, Option<Vec<u8>>)> {
    let name = one(&["applications/", app()[1], ".desktop"]);
    let of_all = sys::env(c"XDG_DATA_DIRS").map(|d| d.to_bytes()).filter(|d| !d.is_empty()).unwrap_or(b"/usr/local/share:/usr/share");
    for d in of_all.split(|b| *b == b':') { let mut p: Vec<u8> = carb::gather(d.iter().copied().chain([b'/'])); p.add(name.as_bytes()); if sys::file(&p).is_some() { return None } }
    let mut p = home(c"XDG_DATA_HOME", "/.local/share")?;
    p.add(name.as_bytes());
    let is = sys::file(&p);
    if is.as_ref().is_some_and(|is| !is.split(|b| *b == b'\n').any(|l| l.starts_with(b"X-Carb="))) { None } else { Some((p, is)) }
}
fn lay(p: &[u8], s: &str) -> bool { if let Some(dir) = p.iter().rposition(|b| *b == b'/').and_then(|i| p.get(..i)) { sys::make(dir) } sys::put(&utf8(p), s.as_bytes(), false) }
/// What the parts have for the page: the first word of the addresses that this program opens, and what `offers` has written.
static ANSWERS: Once<&'static str> = Once::new();
static OFFERS: Last<String> = Last::new();
static WRITTEN: AtomicBool = AtomicBool::new(false);
/// The desktop finds this program by addresses that begin so. Where the app starts: the page is written after that.
#[cfg(feature = "parts")] pub fn answers(scheme: &'static str) { ANSWERS.set(scheme) }
/// Before the window is, so that the desktop knows whose it is.
pub(crate) fn known() {
    WRITTEN.store(true, Relaxed);
    let (Some((p, is)), Some((_, art)), mut svg) = (ours(), APP.get(), String::new()) else { return };
    art.svg(&mut carb::Out(&mut svg));
    if sys::file(icon().as_bytes()).is_none_or(|f| f != svg.as_bytes()) { sys::put(&icon(), svg.as_bytes(), false); }
    let (mut s, offers) = (page(), OFFERS.take());
    if let Some(a) = ANSWERS.get() { s.add(&*one(&["MimeType=", KIND, a, ";\n"])); starts(&mut s, "%u") } else { starts(&mut s, "") }
    s.add(offers.as_deref().unwrap_or("X-Carb=0\n"));
    if let Some(o) = offers { OFFERS.put(o) }
    let new = is.is_none_or(|is| is != s.as_bytes()) && lay(&p, &s);
    #[cfg(feature = "parts")] if let Some(a) = ANSWERS.get() { finds(&p, a, new) }
    #[cfg(not(feature = "parts"))] let _ = new;
}
/// The kind of an address, as a desktop calls it.
const KIND: &str = "x-scheme-handler/";
/// A desktop looks for a kind in a list that this program of its own writes from all pages, for packages just as for us.
#[cfg(feature = "parts")]
fn finds(page: &[u8], scheme: &str, new: bool) {
    let Some(dir) = page.iter().rposition(|b| *b == b'/').and_then(|i| page.get(..i)) else { return };
    let (line, list) = (one(&[KIND, scheme, "="]), sys::file(&carb::gather(dir.iter().chain(b"/mimeinfo.cache").copied())).unwrap_or_default());
    let has = |l: &[u8]| l.strip_prefix(line.as_bytes()).is_some_and(|l| l.split(|b| *b == b';').any(|p| p.strip_suffix(b".desktop") == Some(app()[1].as_bytes())));
    if new || !list.split(|b| *b == b'\n').any(has) { sys::start("update-desktop-database", &[&utf8(dir)], None, None); }
}
/// The page by which the desktop starts this program with `word` when the person logs in. `more` tells one from another.
#[cfg(feature = "parts")]
fn at(more: &str) -> Option<(Vec<u8>, String)> {
    let mut dir = home(c"XDG_CONFIG_HOME", "/.config")?;
    dir.add(b"autostart".as_slice());
    let p = one(&[&utf8(&dir), "/", app()[1], more, ".desktop"]);
    Some((dir, p))
}
/// From now on, or (`None`) no longer.
#[cfg(feature = "parts")]
pub fn at_login(more: &str, word: Option<&str>) {
    let Some((dir, p)) = at(more) else { return };
    let Some(word) = word else { return sys::remove(&p) };
    sys::make(&dir);
    let mut s = page();
    starts(&mut s, word);
    sys::put(&p, s.as_bytes(), true);
}
/// What stands there now.
#[cfg(feature = "parts")] pub fn login(more: &str) -> Option<Vec<u8>> { sys::file(at(more)?.1.as_bytes()) }
/// What a right press on the program in the bar offers: a word for the program, a name and a file with a picture, which `draw`
/// makes where it is not. `mark`: of the pictures.
#[cfg(feature = "parts")]
pub fn offers(mark: u32, all: &[(String, &str, String)], draw: impl Fn(usize) -> String) -> Option<()> {
    let mut s = String::new();
    carb::Out(&mut s).str("X-Carb=").num(mark).str("\nActions=");
    for i in 0..all.len() as u32 { carb::Out(&mut s).num(i).str(";"); }
    for (i, (word, name, picture)) in all.iter().enumerate() {
        carb::Out(&mut s).str("\n\n[Desktop Action ").num(i as u32).str("]\nName=").str(name).str("\nIcon=").str(picture).str("\n");
        starts(&mut s, word);
    }
    s.add("\n");
    let same = ours()?.1.is_some_and(|is| is.ends_with(s.as_bytes()));
    for (i, (_, _, p)) in all.iter().enumerate() { if !same || sys::file(p.as_bytes()).is_none() { sys::put(p, draw(i).as_bytes(), false); } }
    OFFERS.put(s);
    // the person has chosen another language since
    if WRITTEN.load(Relaxed) { known(); }
    Some(())
}
