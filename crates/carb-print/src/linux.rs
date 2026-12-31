//! The print window belongs to the desktop and is asked for at its portal: first which printer and which paper, and then, with
//! the pages for that, to print. A desktop without one shows the pages in the program it has for such files, which prints too.
use crate::{Size, UNIT, WANTS};
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::Grow;
use carb_linux::{aside, bus::{Get, Put, portal}, news, shown};
use carb::Last;
use core::sync::atomic::Ordering::Relaxed;
const PRINT: &str = "org.freedesktop.portal.Print";
/// By this number the desktop knows what the person has chosen; `None`: it was not asked.
static CHOSEN: Last<Option<u32>> = Last::new();
pub fn open() {}
pub fn can() -> bool { true }
fn wants(size: Size, chosen: Option<u32>) { CHOSEN.put(chosen); WANTS.put(size); news() }
pub fn show(name: &str) -> bool {
    let mut b = Put::default();
    b.s("").s(name);
    for _ in 0..3 { b.many(8, |_| {}); }
    aside(Box::new(move || match portal(PRINT, "PreparePrint", "ssa{sv}a{sv}a{sv}", b, chosen) {
        None => wants(Size::A4, None),
        // the person has turned away
        Some(None) => {}
        Some(Some((size, n))) => wants(size, Some(n)),
    }));
    true
}
pub fn made(_: Size, _: u32, file: Vec<u8>) {
    let (Some(chosen), name) = (CHOSEN.take(), crate::NAME.with(|n| n.clone()).unwrap_or_default()) else { return };
    aside(Box::new(move || if chosen.and_then(|n| goes(&name, &file, n)).is_none() && seen(&name, &file).is_none() { crate::FAILED.store(true, Relaxed); news() }))
}
/// `None`: this desktop cannot.
fn goes(name: &str, file: &[u8], chosen: u32) -> Option<()> {
    let mut b = Put::default();
    b.s("").s(name).h(carb_linux::memory(file)?).many(8, |b| { b.one().s("token").g("u").u(chosen); });
    portal(PRINT, "Print", "ssha{sv}", b, |mut b| b.u()).filter(|n| *n < 2).map(drop)
}
/// In the program for such files. The folder is this person's alone, and empty after the next start of the machine.
fn seen(name: &str, file: &[u8]) -> Option<()> {
    let mut p = String::new();
    let dir = carb_linux::env(c"XDG_RUNTIME_DIR")?.to_str().ok()?;
    for t in [dir, "/", name, ".pdf"] { p.add(t); }
    (carb_linux::save(p.as_bytes(), file) && shown(&p)).then_some(())
}
/// The paper and the number; `None`: the person has turned away.
fn chosen(mut b: Get<'_>) -> Option<(Size, u32)> {
    if b.u() != 0 { return None }
    let (mut all, mut size, mut n) = (b.many(8), Size::A4, 0);
    while all.one() {
        let (key, kind) = (all.s(), all.g());
        match (key, kind) { ("token", "u") => n = all.u(), ("page-setup", "a{sv}") => size = paper(all.many(8)).unwrap_or(size), _ => { all.skip(kind, 32)?; } }
    }
    Some((size, n))
}
/// In millimetres. How large the paper is it says as it lies in the printer; its edges, as it is read.
fn paper(mut b: Get<'_>) -> Option<Size> {
    const KEYS: [&str; 6] = ["Width", "Height", "MarginTop", "MarginRight", "MarginBottom", "MarginLeft"];
    let (mut v, mut lies) = ([0; 6], false);
    while b.one() {
        let (key, kind) = (b.s(), b.g());
        if kind == "d" { let n = (f64::from_bits(b.t()) * UNIT as f64 / 25.4 + 0.5) as i32; if let Some(to) = KEYS.iter().zip(&mut v).find(|k| *k.0 == key) { *to.1 = n } }
        else if (key, kind) == ("Orientation", "s") { lies = b.s().ends_with("landscape") }
        else { b.skip(kind, 32)?; }
    }
    let [w, h, edges @ ..] = v;
    (w > 0 && h > 0).then(|| Size::said(if lies { [h, w] } else { [w, h] }, edges))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Print, pdf, tests::{Page, page as app, paper as screen}};
    use crate::pretend::{Raw, desktop};
    use carb_linux::{Fd, env};
    use std::{env as here, format, fs, path::PathBuf, process::Command, thread, time::{Duration, Instant}};

    /// The paper as a desktop says it.
    fn chose([w, h]: [f64; 2], lies: &str, token: u32) -> Option<(u32, Raw)> {
        let r = Raw::default().s("settings").g("a{sv}").list(8, |r| r.s("n-copies").g("s").s("1"));
        let r = r.to(8).s("page-setup").g("a{sv}").list(8, |r| [("Width", w), ("Height", h), ("MarginTop", 20.0), ("MarginBottom", 5.0), ("MarginLeft", 6.35), ("MarginRight", 6.35)].iter().fold(r.s("PPDName").g("s").s("A4").to(8).s("Orientation").g("s").s(lies), |r, (k, v)| r.to(8).s(k).g("d").d(*v)));
        Some((0, r.to(8).s("token").g("u").u(token)))
    }
    /// The app is told that pages are wanted, and makes them.
    fn pages(a: &Page) -> Size {
        let until = Instant::now() + Duration::from_secs(20);
        loop { if let Some(s) = WANTS.with(|w| *w) { a.print.pages(a, screen); return s } assert!(Instant::now() < until, "nobody wants pages"); thread::sleep(Duration::from_millis(2)) }
    }
    #[test]
    fn the_portal_is_asked_and_gets_the_pages() {
        // where the bus is stands in the environment of a program: the one that asks is another one of us
        let place = "CARB_TRIAL_OF_THE_PRINTER";
        let Some(d) = here::var_os(place).map(PathBuf::from) else {
            let d = here::temp_dir().join(format!("carb-print-{}", std::process::id()));
            fs::create_dir_all(&d).expect("a folder for the test");
            // the program for such files: it only says which one it was given
            let shows = d.join("xdg-open");
            fs::write(&shows, format!("#!/bin/sh\nprintf %s \"$1\" > '{0}/new' && mv '{0}/new' '{0}/opened'\n", d.display())).expect("a program");
            fs::set_permissions(&shows, std::os::unix::fs::PermissionsExt::from_mode(0o755)).expect("a program");
            let is = Command::new(here::current_exe().expect("us")).args(["--exact", "sys::tests::the_portal_is_asked_and_gets_the_pages", "--nocapture"]).env(place, &d).env("DBUS_SESSION_BUS_ADDRESS", format!("unix:path={}", d.join("bus").display()))
                .env("XDG_RUNTIME_DIR", &d).env("PATH", format!("{}:{}", d.display(), here::var("PATH").unwrap_or_default())).output().expect("another one of us");
            let _ = fs::remove_dir_all(&d);
            assert!(is.status.success(), "{}{}", String::from_utf8_lossy(&is.stdout), String::from_utf8_lossy(&is.stderr));
            return
        };
        assert!(env(c"XDG_RUNTIME_DIR").is_some());
        let l = Fd::listen(d.join("bus").to_str().expect("a name").as_bytes()).expect("a bus");
        let mut a = app(60);
        a.print = Print::open();
        assert!(a.print.can());

        // it says which paper there is, and gets the pages for that one
        a.print.show("План 1/2");
        let asked = desktop(&l, PRINT, chose([210.0, 297.0], "portrait", 7));
        assert_eq!((asked.what.as_str(), asked.body), ("PreparePrint", Raw::default().s("").s("План 1_2").list(8, |r| r).list(8, |r| r).list(8, |r| r).0));
        let size = pages(&a);
        assert_eq!(size, Size { w: 6350, h: 8980, edges: [605, 454, 454, 454] }, "as large as that paper, and as much free as the printer needs");
        let asked = desktop(&l, PRINT, Some((0, Raw::default())));
        assert_eq!((asked.what.as_str(), asked.body), ("Print", Raw::default().s("").s("План 1_2").u(0).list(8, |r| r.s("token").g("u").u(7)).0));
        let file = pdf(&a, screen, "План 1_2", size);
        assert!(asked.files.len() == 1 && asked.files[0].all(file.len()) == Some(file), "it is not the file with the pages");

        // the same paper, and it lies
        a.print.show("Задачи");
        desktop(&l, PRINT, chose([210.0, 297.0], "landscape", 8));
        assert_eq!(pages(&a), Size { w: 8980, h: 6350, edges: [605, 454, 454, 454] });
        // the person turns away in the end: nothing else opens
        desktop(&l, PRINT, Some((1, Raw::default())));
        // or at once: nobody wants pages
        a.print.show("Задачи");
        desktop(&l, PRINT, Some((1, Raw::default())));
        thread::sleep(Duration::from_millis(200));
        assert!(WANTS.with(|w| w.is_none()) && !d.join("opened").exists());

        // a desktop without a portal shows the file
        a.print.show("Задачи");
        desktop(&l, PRINT, None);
        assert_eq!(pages(&a), Size::A4);
        let (until, to) = (Instant::now() + Duration::from_secs(20), d.join("Задачи.pdf"));
        while !d.join("opened").exists() { assert!(Instant::now() < until, "nothing shows the file"); thread::sleep(Duration::from_millis(5)) }
        assert_eq!((fs::read_to_string(d.join("opened")).expect("a name"), fs::read(&to).expect("the file")), (to.to_str().expect("a name").into(), pdf(&a, screen, "Задачи", Size::A4)));

        // and where nothing shows such files, the app can say so
        assert!(!a.print.failed());
        fs::write(d.join("xdg-open"), "#!/bin/sh\nexit 3\n").expect("a program");
        a.print.show("Задачи");
        desktop(&l, PRINT, None);
        pages(&a);
        let until = Instant::now() + Duration::from_secs(20);
        while !a.print.failed() { assert!(Instant::now() < until, "nothing shows the file, and nobody says so"); thread::sleep(Duration::from_millis(5)) }
        a.print.show("Задачи");
        assert!(!a.print.failed(), "a new wish begins anew");
        desktop(&l, PRINT, Some((1, Raw::default())));
    }
}
