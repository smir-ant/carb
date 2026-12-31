//! The sheet of the system asks back what it is to show: that is `asked`. A file is one on the disk first, on a thread of its
//! own. Everything goes out by a message to our window, for the system calls back from inside such a call.
#![allow(unsafe_code)]
use alloc::string::String;
use carb::{Last, Out, gather, one};
use carb_windows::{Ear, ear, Hwnd, NEWS, Path, SECOND, app, moment, news, objects, place, rt::{self, Any, Event, Id, Object, Text, over}, turn, visit};
use core::{mem::forget, sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}};

objects! {
    Sheets(0x3a3d_cd6c, 0x3eab, 0x43dc, [0xbc, 0xde, 0x45, 0x67, 0x1c, 0xe8, 0x00, 0xc8]) { 3 of(w: Hwnd, id: &'static Id) -> Sheet; 4 show(w: Hwnd); }
    Here(0xc54e_c2ec, 0x9f97, 0x4d63, [0x98, 0x68, 0x39, 0x5e, 0x27, 0x1a, 0xd8, 0xf5]) { 6 is() -> u32; }
    Sheet(0xa5ca_ee9b, 0x8708, 0x49d1, [0x8d, 0x36, 0x67, 0xd2, 0x5a, 0x8d, 0xa0, 0x0c]) { 6 hear(h: &'static Event<Asks>) -> i64; }
    Asks(0xcb8b_a807, 0x6ac5, 0x43c9, [0x8a, 0xc5, 0x9b, 0xa2, 0x32, 0x16, 0x31, 0x82]) { 6 request() -> Request; }
    Request(0x4341_ae3b, 0xfc12, 0x4e53, [0x8c, 0x02, 0xac, 0x71, 0x4c, 0x41, 0x5a, 0x27]) { 6 parcel() -> Parcel; }
    Parcel(0x61eb_f5c7, 0xefea, 0x4346, [0x95, 0x54, 0x98, 0x1d, 0x7e, 0x19, 0x8f, 0xfe]) { 7 about() -> About; 16 text(t: &Text); 22 files(all: &Files); }
    About(0xcd1c_93eb, 0x4c4c, 0x443a, [0xa8, 0xd3, 0xf5, 0xc2, 0x41, 0xe9, 0x16, 0x89]) { 7 title(t: &Text); }
    Folders(0x08f3_27ff, 0x85d5, 0x48b9, [0xae, 0xe9, 0x28, 0x51, 0x1e, 0x33, 0x9f, 0x9f]) { 6 at(path: &Text) -> LaterFolder; }
    Folder(0x72d1_cb78, 0xb3ef, 0x4f75, [0xa8, 0x0b, 0x6f, 0xd9, 0xda, 0xe2, 0x94, 0x4b]) { 15 all() -> LaterFiles; }
    Files(0xbb8b_8418, 0x65d1, 0x544b, [0xb0, 0x83, 0x6d, 0x17, 0x2f, 0x56, 0x8c, 0x73]) {}
    LaterFolder(0x6be9_e7d7, 0xe83a, 0x5cbc, [0x80, 0x2c, 0x17, 0x68, 0x96, 0x0b, 0x52, 0xc3]) { 8 get() -> Folder; }
    LaterFiles(0x4b1c_0fd7, 0x7a01, 0x5e7a, [0xa6, 0xfe, 0xbe, 0x45, 0x00, 0x28, 0x3f, 0x23]) { 8 get() -> Any; }
}
const CLASS: &str = "Windows.ApplicationModel.DataTransfer.DataTransferManager";

enum Goes { Text(String), File(String, Files) }
// SAFETY: a list of files of this system belongs to no thread, and says so (it is "agile").
unsafe impl Send for Goes {}
/// The last wish, until our window has heard of it; and what the sheet will ask for.
static NEXT: Last<Goes> = Last::new();
static GIVES: Last<Goes> = Last::new();

static EAR: Ear = Ear::new(|w, m, _, _| {
    if m == NEWS && let Some(g) = NEXT.take() { GIVES.put(g); sheet(w); }
    None
});
pub fn open() { rt::begin(); ear(&EAR) }
/// 0: nobody has asked, 1: no.
static IS: AtomicU32 = AtomicU32::new(0);
pub fn can() -> bool {
    if IS.load(Relaxed) == 0 { IS.store(1 + rt::factory::<Here>(CLASS).and_then(|h| h.is()).is_some_and(|n| n != 0) as u32, Relaxed) }
    IS.load(Relaxed) == 2
}
pub fn show(a: String, map: Option<String>) -> bool { visit(map.unwrap_or(a)); true }
pub fn text(s: &str) { wish(Goes::Text(one(&[s]))) }
fn wish(g: Goes) { NEXT.put(g); news() }
pub fn file(name: &str, _: &str, b: &[u8]) {
    let (n, b) = (one(&[name]), gather(b.iter().copied()));
    turn(move || if let Some(f) = place("share").and_then(|all| room(&all, &n, &b)).and_then(|d| files(&d.text())) { wish(Goes::File(n, f)) });
}

/// Writes it into a folder of its own, for others see the name of the file. Who gets it may read it much later, so it stays for
/// a day; then the next one takes it away.
fn room(all: &Path, name: &str, b: &[u8]) -> Option<Path> {
    // hundredths of a second since 1970
    let now = moment() / (SECOND / 100) - 1_164_447_360_000;
    for old in all.within().iter().filter(|d| d.parse::<i64>().is_ok_and(|at| at < now - 8_640_000)) { all.and("\\").and(old).clear() }
    let mut own = String::new();
    Out(&mut own).str("\\").num((now / 100) as u32).two((now % 100) as u32);
    let dir = all.and(&own);
    for d in [all, &dir] { d.folder() }
    dir.and("\\").and(name).put(b).then_some(dir)
}
/// The files of a folder, as the sheet takes them.
fn files(dir: &str) -> Option<Files> {
    let folder = over(rt::factory::<Folders>("Windows.Storage.StorageFolder")?.at(&Text::new(dir))?)?.get()?;
    rt::to(&over(folder.all()?)?.get()?)
}

fn sheet(w: Hwnd) -> Option<()> {
    static MET: AtomicBool = AtomicBool::new(false);
    let all = rt::factory::<Sheets>(CLASS)?;
    if !MET.load(Relaxed) { meet(&all, w)?; MET.store(true, Relaxed) }
    all.show(w)
}
/// The sheet of this window asks us from now on; it is there as long as the window.
fn meet(all: &Sheets, w: Hwnd) -> Option<()> { let s = all.of(w, &Sheet::ID)?; s.hear(&ASKED)?; forget(s); Some(()) }
fn fill(p: &Parcel, g: &Goes) -> Option<()> {
    // without a title the sheet shows nothing at all
    let title = |s: &str| p.about()?.title(&Text::new(s));
    match g { Goes::Text(t) => { title(app()[0])?; p.text(&Text::new(t)) } Goes::File(n, f) => { title(n)?; p.files(f) } }
}
/// The sheet asks what it is to show.
static ASKED: Event<Asks> = Event::new(Id(0xec6f_9cc8, 0x46d0, 0x5e0e, [0xb4, 0xd2, 0x7d, 0x77, 0x73, 0xae, 0x37, 0xa0]), gives);
fn gives(a: &Asks) { if let Some(g) = GIVES.take() { a.request().and_then(|r| fill(&r.parcel()?, &g)); } }

/// With the real objects of the system, and no sheet: that would stand on the screen of whoever runs this.
#[cfg(test)]
mod tests {
    use super::*;
    use carb_windows::rt::{Got, Ptr as P};
    use std::mem::ManuallyDrop;
    use std::{env, fs, path::PathBuf, ptr::null_mut, sync::mpsc, time::Duration};
    #[link(name = "user32", kind = "raw-dylib")] unsafe extern "system" {
        fn CreateWindowExW(more: u32, class: *const u16, title: *const u16, how: u32, x: i32, y: i32, w: i32, h: i32, of: P, menu: P, whose: P, with: P) -> P;
        fn DestroyWindow(w: P) -> i32;
    }
    objects! {
        Seen(0x61eb_f5c7, 0xefea, 0x4346, [0x95, 0x54, 0x98, 0x1d, 0x7e, 0x19, 0x8f, 0xfe]) { 6 view() -> View; 7 about() -> Title; }
        View(0x7b84_0471, 0x5900, 0x4d85, [0xa9, 0x0b, 0x10, 0xcb, 0x85, 0xfe, 0x35, 0x52]) { 12 text() -> LaterText; 19 files() -> LaterFiles; }
        Title(0xcd1c_93eb, 0x4c4c, 0x443a, [0xa8, 0xd3, 0xf5, 0xc2, 0x41, 0xe9, 0x16, 0x89]) { 6 title() -> Text; }
        LaterText(0x3e1f_e603, 0xf897, 0x5263, [0xb3, 0x28, 0x08, 0x06, 0x42, 0x6b, 0x8a, 0x79]) { 8 get() -> Text; }
        Several(0x8557_5a41, 0x06cb, 0x58d0, [0xb9, 0x8a, 0x7c, 0x8f, 0x06, 0xe6, 0xe9, 0xd7]) { 6 at(i: u32) -> Item; 7 count() -> u32; }
        Item(0x4207_a996, 0xca2f, 0x42f7, [0xbd, 0xe8, 0x8b, 0x10, 0x45, 0x7a, 0x7f, 0x30]) { 11 name() -> Text; 12 path() -> Text; }
    }
    extern "system" fn hold(_: P) -> u32 { 1 }
    /// An object whose only answer is another one.
    #[repr(C)] struct Fake { table: *const [P; 7], gives: P }
    unsafe extern "system" fn give(this: *const Fake, out: *mut P) -> i32 { unsafe { *out = (*this).gives }; 0 }
    /// Asks as the sheet does; gives what it would show.
    fn shown(g: Goes) -> Seen {
        let p: Parcel = rt::make("Windows.ApplicationModel.DataTransfer.DataPackage").expect("a parcel");
        let (hold, give, none): (P, P, P) = (hold as *const () as P, give as *const () as P, null_mut());
        let table = [none, none, hold, none, none, none, give];
        // the one that is given away
        let raw = p.obj().raw();
        forget(rt::to::<Parcel>(&p));
        let request = Fake { table: &table, gives: raw };
        let asks = Fake { table: &table, gives: (&raw const request).cast_mut().cast() };
        GIVES.put(g);
        // SAFETY: objects with the entries that are called.
        if let Some(a) = unsafe { Asks::got((&raw const asks).cast_mut().cast()) } { gives(&ManuallyDrop::new(a)) }
        assert!(GIVES.take().is_none(), "it is given once");
        rt::to(&p).expect("the same parcel")
    }
    struct Home(PathBuf);
    impl Drop for Home { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    #[test]
    fn the_sheet_gets_what_was_meant() {
        rt::begin();
        let p = shown(Goes::Text("два\nслова".to_owned()));
        assert_eq!(p.about().and_then(|a| a.title()).map(|t| t.string()).as_deref(), Some(app()[0]));
        assert_eq!(p.view().and_then(|v| over(v.text()?)?.get()).map(|t| t.string()).as_deref(), Some("два\nслова"));

        let home = Home(env::temp_dir().join(std::format!("carb-share-{}", std::process::id())));
        let all = home.0.join("share");
        let ago = |hours: u128| (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).expect("a clock").as_millis() / 10 - hours * 360_000).to_string();
        let [old, new] = [ago(25), ago(23)];
        for (d, f) in [(old.as_str(), "old.txt"), (&new, "new.txt"), ("other", "not ours.txt")] { fs::create_dir_all(all.join(d)).expect("a folder"); fs::write(all.join(d).join(f), "x").expect("a file"); }
        let (dir, (tell, hear)) = (Path::new(&[all.to_str().expect("a name")]), mpsc::channel());
        // made on one thread, which has ended when the sheet asks on another
        rt::aside(Box::new(move || { let made = room(&dir, "п 1.txt", b"bytes").and_then(|d| files(&d.text())); tell.send(made.map(|f| Goes::File("п 1.txt".to_owned(), f))).expect("somebody waits") }));
        let g = hear.recv_timeout(Duration::from_secs(20)).expect("an answer").expect("a file for the sheet");
        std::thread::sleep(Duration::from_millis(100));
        let p = shown(g);
        assert_eq!(p.about().and_then(|a| a.title()).map(|t| t.string()).as_deref(), Some("п 1.txt"));
        let l: Several = p.view().and_then(|v| rt::to(&over(v.files()?)?.get()?)).expect("a list of files");
        let i = l.at(0).expect("a file");
        assert_eq!((l.count(), i.name().map(|t| t.string()).as_deref(), fs::read(i.path().expect("a place").string()).expect("the file")), (Some(1), Some("п 1.txt"), b"bytes".to_vec()));
        assert_eq!((all.join(&old).exists(), all.join(&new).exists(), all.join("other").exists()), (false, true, true), "what is older than a day is gone, and nothing else");
    }
    #[test]
    fn the_sheet_of_a_window_asks_us() {
        rt::begin();
        assert!(can(), "this Windows has a sheet");
        // SAFETY: a window nobody sees, of a kind every Windows has.
        unsafe {
            let w = CreateWindowExW(0, Path::new(&["STATIC"]).at(), Path::new(&[""]).at(), 0, 0, 0, 1, 1, null_mut(), null_mut(), null_mut(), null_mut());
            assert!(!w.is_null() && rt::factory::<Sheets>(CLASS).and_then(|s| meet(&s, Hwnd::from(w))).is_some());
            DestroyWindow(w);
        }
    }
}
