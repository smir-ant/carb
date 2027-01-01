//! One HTML file with the program inside: opened from a disk or a server, it needs nothing else.
use crate::{App, Error, base64, icon, library, only, pack, read, signs, text, who, write};
use std::path::PathBuf;

pub const TARGET: &str = "wasm32-unknown-unknown";
pub fn module(app: &App) -> Result<Vec<u8>, Error> {
    let link = |flag: &str| library(app, TARGET, &[flag.to_owned()]);
    read(&link("-Cstrip=symbols").map_err(|e| who::panics(&app.home, e, || link("-Clink-arg=--allow-undefined")))?)
}
/// The page as it ships, without its comments and indents. The program in it is deflated, and so is the first script. Both lie
/// in it as they are, two bytes to a letter (`letters`): so the page is a text of 16-bit letters, `bytes` of it.
pub fn html(app: &App) -> Result<String, Error> {
    let [_, shell] = &app.shells;
    let page = only(&text(&shell.join("page.html"))?, &app.does)?;
    // what an app takes of the system brings its script, and whatever is asked of that is looked for after every event
    let (mut parts, mut after) = (String::new(), "");
    if !app.web.is_empty() { parts += &text(&shell.join("rooms.js"))?; after = "; hear()" }
    // each in a room of its own: two parts may call two things by one name
    for p in &app.web { let s = p.text("web.js")?; if !s.is_empty() { parts += &format!("room(() => {{\n{s}}});\n") } }
    // what several of them do alike, if one of them does it
    let shared = text(&shell.join("shared.js"))?;
    let calls = |l: &&str| l.strip_prefix("const ").and_then(|l| l.split(' ').next()).is_some_and(|name| parts.contains(&format!("{name}(")));
    parts = shared.lines().filter(calls).map(|l| format!("{l}\n")).collect::<String>() + &parts;
    if parts.contains("{sign}") { parts = parts.replace("{sign}", &format!("data:image/png;base64,{}", base64(&icon::sign(app)?.0))) }
    let [light, dark] = &app.page;
    let page = page.replace("{label}", &signs(&app.label)).replace("{icon}", &icon::web(app)?).replace("{id}", &app.id).replace("{name}", &app.name).replace("{light}", light).replace("{dark}", dark);
    // the scripts of the parts come last: what looks like one of these places there is a word of theirs
    let page = page.replace("{after}", after).replace("{parts}", &parts);
    let html = page.lines().map(str::trim_start).filter(|l| !l.is_empty() && !l.starts_with("//")).collect::<Vec<_>>().join("\n");
    let (head, rest) = html.split_once("<script>").ok_or(Error::Failed("page.html has no script".into()))?;
    let (script, tail) = rest.split_once("</script>\n").ok_or(Error::Failed("page.html has no second script".into()))?;
    let packed = |name: &str, b: &[u8]| { let b = pack::zlib(name, b).map_err(Error::Failed)?; Ok::<_, Error>(format!("\"{}\", {}", letters(&b), b.len())) };
    Ok(head.to_owned() + &tail.replace("{script}", &packed("script", script.as_bytes())?).replace("{wasm}", &packed("wasm", &module(app)?)?))
}
pub fn page(app: &App) -> Result<PathBuf, Error> {
    let to = app.out.join(format!("{}.html", app.name));
    write(&to, bytes(&html(app)?))?;
    // what works while the page is away is a script of its own beside it: a browser takes it from nowhere else
    for p in &app.web { let s = p.text("worker.js")?; if !s.is_empty() { write(&to.with_extension("js"), s)?; } }
    Ok(to)
}
/// The file of a page. It begins with the mark that a browser believes more than whatever the server says of its letters.
pub fn bytes(html: &str) -> Vec<u8> { "\u{feff}".encode_utf16().chain(html.encode_utf16()).flat_map(u16::to_le_bytes).collect() }
/// Bytes as the letters of a string in a script, two in each. What is no letter, or means something in a page or in a string, has
/// a mark before it and one bit turned: one in thirty. (base64 takes a third more, and it is the same after a server packs it.)
fn letters(b: &[u8]) -> String {
    const MARK: u16 = 1;
    let mut s = String::with_capacity(b.len() * 2);
    for two in b.chunks(2) {
        let u = u16::from_le_bytes([two[0], two.get(1).copied().unwrap_or(0)]);
        let as_it_is = !matches!(u, 0 | MARK | 0x0a | 0x0d | 0x22 | 0x3c | 0x5c | 0xfffe | 0xffff);
        match char::from_u32(u32::from(u)).filter(|_| as_it_is) { Some(c) => s.push(c), None => s.extend([MARK, u ^ 0x8000].map(|u| char::from_u32(u32::from(u)).unwrap_or_default())) }
    }
    s
}
/// Every pair of bytes comes back as the page reads it, and nothing in it ends the string or the script.
#[test]
fn letters_hold_every_pair_of_bytes() {
    let all: Vec<u8> = (0..=u16::MAX).flat_map(u16::to_le_bytes).chain([7]).collect();
    let s = letters(&all);
    assert!(s.chars().all(|c| !"\0\n\r\"<\\\u{fffe}\u{ffff}".contains(c) && c.len_utf16() == 1), "a letter that a page or a string takes for something else");
    let (mut back, mut turned) = (Vec::new(), 0);
    for u in s.encode_utf16() { if u == 1 { turned = 0x8000 } else { back.extend((u ^ turned).to_le_bytes()); turned = 0 } }
    assert_eq!(back[..all.len()], all);
    assert_eq!(bytes("a<"), [0xff, 0xfe, b'a', 0, b'<', 0]);
}
