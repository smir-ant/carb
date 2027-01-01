//! The portal of the desktop shows its dialog and answers with addresses; each wish has a thread and a line to the bus of its
//! own. What another program sends is a file on the command line; what is dropped, a list of addresses.
use crate::{How, Pick, Said, address, begin, came, end, whole};
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::Grow;
use carb_linux::{Ear, aside, bus::{Get, Put, portal}, busy, ear, file, look, news, utf8};

static EAR: Ear = Ear::new(sent);
pub fn open() {
    ear(&EAR);
    carb_linux::drops(dropped);
    let all = file(b"/proc/self/cmdline").unwrap_or_default();
    sent(b".", all.get(all.iter().position(|b| *b == 0).map_or(0, |n| n + 1)..).unwrap_or(&[]));
}
fn over(n: u32, how: Said) { end(n, how); news() }
/// One address in a line; a line that begins with `#` speaks about them.
fn dropped(list: &[u8]) {
    let all = carb::gather(list.split(|b| *b == b'\n').filter_map(|l| address::path(core::str::from_utf8(l).ok()?)));
    if all.is_empty() { return }
    let n = begin();
    aside(Box::new(move || bring(n, How::Dropped, &all)))
}
/// Words of a command line, seen from `dir`: those that are there. An address of the app is no file.
fn sent(dir: &[u8], words: &[u8]) {
    let mut all: Vec<Vec<u8>> = Vec::new();
    for w in words.split(|b| *b == 0).filter(|w| !w.is_empty()) {
        let mut p = Vec::new();
        if !w.starts_with(b"/") { p.add(dir); p.add(b'/'); }
        p.add(w);
        if look(&p).is_some() { all.add(p); }
    }
    if all.is_empty() { return }
    let n = begin();
    aside(Box::new(move || bring(n, How::Sent, &all)))
}
/// Reads them one after another, and hands over each as soon as it is here.
fn bring(n: u32, how: How, all: &[Vec<u8>]) {
    let mut said = Said::Nothing;
    for p in all { said = said.max(came(&utf8(p), how, look(p).ok_or(Said::Failed).and_then(|f| whole(|to| f.more(to))))); news() }
    over(n, said)
}
pub fn pick(n: u32, what: Pick, some: bool) {
    aside(Box::new(move || match ask("OpenFile", |b| options(b, Some((what, some)), "")) { Ok(all) => bring(n, How::Picked, &all), Err(how) => over(n, how) }))
}
pub fn save(n: u32, name: String, bytes: Vec<u8>) {
    aside(Box::new(move || {
        let to = ask("SaveFile", |b| options(b, None, &name));
        busy(true);
        let how = to.map_or_else(|how| how, |all| if all.first().is_some_and(|p| carb_linux::save(p, &bytes)) { Said::Done } else { Said::Failed });
        busy(false);
        over(n, how)
    }))
}
/// No window of ours to belong to, a title of the portal's own, and what is wanted.
fn options(b: &mut Put, open: Option<(Pick, bool)>, name: &str) {
    b.s("").s("").many(8, |b| match open {
        Some((what, some)) => {
            b.one().s("multiple").g("b").u(some as u32);
            if what != Pick::Any { b.one().s("filters").g("a(sa(us))").many(8, |b| { b.one(); match what { Pick::Ending(all) => { b.s(&crate::endings(what, "*.", " ")).many(8, |b| for e in all { b.one().u(0).s(&any_case(e)); }); } _ => { b.s("image/*").many(8, |b| { b.one().u(1).s("image/*"); }); } } }); }
        }
        None => { b.one().s("current_name").g("s").s(name); }
    });
}
/// `*.[tT][xX][tT]`: a desktop tells large letters from small ones.
fn any_case(ending: &str) -> String {
    let mut s = String::new();
    s.add("*.");
    for c in ending.chars() { if c.is_ascii_alphabetic() { for c in ['[', c.to_ascii_lowercase(), c.to_ascii_uppercase(), ']'] { s.add(c); } } else { s.add(c); } }
    s
}
/// `Err(Nothing)`: the person has turned away.
fn ask(what: &str, options: impl FnOnce(&mut Put)) -> Result<Vec<Vec<u8>>, Said> {
    let mut b = Put::default();
    options(&mut b);
    portal("org.freedesktop.portal.FileChooser", what, "ssa{sv}", b, answer).unwrap_or(Err(Said::Failed))
}
/// Zero and what was chosen; 1: the person has turned away.
fn answer(mut b: Get<'_>) -> Result<Vec<Vec<u8>>, Said> {
    match b.u() { 0 => {} 1 => return Err(Said::Nothing), _ => return Err(Said::Failed) }
    let mut all = b.many(8);
    while all.one() {
        let (key, kind) = (all.s(), all.g());
        if (key, kind) != ("uris", "as") { all.skip(kind, 32).ok_or(Said::Failed)?; continue }
        let (mut l, mut paths) = (all.many(4), Vec::new());
        while let u @ [_, ..] = l.s().as_bytes() { paths.add(core::str::from_utf8(u).ok().and_then(address::path).ok_or(Said::Failed)?); }
        return Ok(paths)
    }
    Err(Said::Failed)
}

/// With a portal of our own that speaks as the descriptions of D-Bus and of `org.freedesktop.portal` say; no desktop is asked.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{File, Files, tests::{alone, files}};
    use crate::pretend::{Raw, desktop};
    use carb_linux::Fd;
    use std::{env, format, fs, path::{Path, PathBuf}, process::Command, thread, time::{Duration, Instant}};

    /// The addresses, as the portal gives them, behind something that nobody has asked for.
    fn chosen(uris: &[String]) -> Raw { Raw::default().s("choices").g("a(ss)").list(8, |r| r.to(8).s("a").s("b")).to(8).s("uris").g("as").list(4, |r| uris.iter().fold(r, |r, u| r.s(u))) }
    fn ended(f: &mut Files) -> (Said, Vec<File>) {
        let until = Instant::now() + Duration::from_secs(20);
        while f.said() == Said::Waits { assert!(Instant::now() < until, "it waits for ever"); thread::sleep(Duration::from_millis(2)) }
        (f.said(), core::iter::from_fn(|| f.take()).collect())
    }
    fn address_of(p: &Path) -> String { let mut s = String::from("file://"); for b in p.to_str().expect("a name").bytes() { if b.is_ascii_alphanumeric() || b"/.-_".contains(&b) { s.push(b as char) } else { s += &format!("%{b:02X}") } } s }
    fn folder(name: &str) -> PathBuf { let d = env::temp_dir().join(format!("carb-files-{name}-{}", std::process::id())); fs::create_dir_all(&d).expect("a folder for the test"); d }

    #[test]
    fn the_portal_is_asked_and_answers() {
        // where the bus is stands in the environment of a program: the one that asks is another one of us
        let place = "CARB_TRIAL_OF_THE_PORTAL";
        let Some(d) = env::var_os(place).map(PathBuf::from) else {
            let d = folder("portal");
            let is = Command::new(env::current_exe().expect("us")).args(["--exact", "sys::tests::the_portal_is_asked_and_answers", "--nocapture"]).env(place, &d).env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}", d.join("bus").display())).output().expect("another one of us");
            let _ = fs::remove_dir_all(&d);
            assert!(is.status.success(), "{}{}", String::from_utf8_lossy(&is.stdout), String::from_utf8_lossy(&is.stderr));
            return
        };
        let (_one, mut f, l) = (alone(), files(100), Fd::listen(d.join("bus").to_str().expect("a name").as_bytes()).expect("a bus"));
        let (one, two, large) = (d.join("п %1.txt"), d.join("two.md"), d.join("large"));
        fs::write(&one, "first").expect("a file"); fs::write(&two, "second").expect("a file"); fs::write(&large, [7; 101]).expect("a file");

        f.pick(Pick::Ending(&["txt", "7z"]));
        let asked = desktop(&l, "FileChooser", Some((0, chosen(&[address_of(&one)])))).body;
        assert_eq!(ended(&mut f), (Said::Done, std::vec![File { name: "п %1.txt".into(), bytes: b"first".to_vec(), how: How::Picked }]));
        assert_eq!(asked, Raw::default().s("").s("").list(8, |r| r.to(8).s("multiple").g("b").u(0).to(8).s("filters").g("a(sa(us))").list(8, |r| r.to(8).s("*.txt *.7z").list(8, |r| r.to(8).u(0).s("*.[tT][xX][tT]").to(8).u(0).s("*.7[zZ]")))).0);

        f.pick_some(Pick::Any);
        let asked = desktop(&l, "FileChooser", Some((0, chosen(&[address_of(&large), address_of(&two), address_of(&d)])))).body;
        let (said, all) = ended(&mut f);
        assert_eq!((said, all.len(), all[0].name.as_str()), (Said::Failed, 1, "two.md"), "one is too large, and one is a folder");
        assert_eq!(asked, Raw::default().s("").s("").list(8, |r| r.to(8).s("multiple").g("b").u(1)).0);

        f.pick(Pick::Pictures);
        desktop(&l, "FileChooser", Some((1, Raw::default())));
        assert_eq!(ended(&mut f), (Said::Nothing, Vec::new()), "the person has turned away");
        f.pick(Pick::Any);
        desktop(&l, "FileChooser", None);
        assert_eq!(ended(&mut f), (Said::Failed, Vec::new()), "a desktop without a portal");

        let to = d.join("saved.txt");
        fs::write(&to, "what was there").expect("a file");
        f.save("plan 1/2.txt", b"new".to_vec());
        let asked = desktop(&l, "FileChooser", Some((0, chosen(&[address_of(&to)])))).body;
        assert_eq!((ended(&mut f), fs::read(&to).expect("the file")), ((Said::Done, Vec::new()), b"new".to_vec()));
        assert_eq!(asked, Raw::default().s("").s("").list(8, |r| r.to(8).s("current_name").g("s").s("plan 1_2.txt")).0);
        assert!(!d.join("saved.txt.part").exists(), "something is left beside it");
    }
    #[test]
    fn a_command_line_names_files_and_other_things() {
        let (_one, d, mut f) = (alone(), folder("sent"), files(100));
        let dir = d.to_str().expect("a name").to_owned();
        fs::write(d.join("a b.txt"), "here").expect("a file");
        sent(dir.as_bytes(), b"app.id:5\0keep\0nothing.txt\0");
        assert_eq!(f.said(), Said::Nothing, "an address and a word are no files");
        sent(dir.as_bytes(), format!("a b.txt\0{dir}/a b.txt").as_bytes());
        let (said, all) = ended(&mut f);
        assert_eq!((said, all.iter().map(|f| (f.name.as_str(), f.bytes.as_slice(), f.how)).collect::<Vec<_>>()), (Said::Done, std::vec![("a b.txt", b"here".as_slice(), How::Sent); 2]));
        dropped(format!("# a note\r\n{}\r\nhttps://a/b\r\n{}\r\n", address_of(&d.join("a b.txt")), address_of(&d.join("gone.txt"))).as_bytes());
        let (said, all) = ended(&mut f);
        assert_eq!((said, all), (Said::Failed, std::vec![File { name: "a b.txt".into(), bytes: b"here".to_vec(), how: How::Dropped }]), "one is there, and one is not");
        dropped(b"https://a/b\r\n");
        assert_eq!(f.said(), Said::Failed, "an address that is no file begins nothing");
        let _ = fs::remove_dir_all(&d);
    }
}
