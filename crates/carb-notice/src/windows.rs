//! The system keeps what is to come and shows it while the app is closed. A tap opens an address of the app (`id:key:number`),
//! so it is the same whether the app runs or not, and the key is a number that no page in a browser knows. Windows has no clock in a notice: it says until when.
use crate::{Notice, When};
use alloc::{string::String, vec::Vec};
use carb::{Drawing, Every, Grow, Out, one};
#[cfg(not(test))] use carb_windows::app;
use carb_windows::{ADDRESS, Ear, Path, SECOND, answers, clock, ear, home, key, moment, moment_of, news, objects, once, opened_with, place, register, rt::{self, Text}, turn, visit};
use core::sync::atomic::{AtomicBool, Ordering::Relaxed};
pub fn opened() -> Option<u32> { opened_with(ADDRESS) }
pub const WAIT_FOR_US: bool = false;

objects! {
    Source(0x6cd0e74e, 0xee65, 0x4489, [0x9e, 0xbf, 0xca, 0x43, 0xe8, 0x7b, 0xa6, 0x37]) { 6 load(xml: &Text); }
    Document(0xf7f3a506, 0x1e87, 0x42d6, [0xbc, 0xfb, 0xb8, 0xc8, 0x09, 0xfa, 0x54, 0x94]) {}
    Manager(0x50ac103f, 0xd235, 0x4598, [0xbb, 0xef, 0x98, 0xfe, 0x4d, 0x1a, 0x3a, 0xd4]) { 7 notifier(app: &Text) -> Notifier; }
    Manager2(0x7ab93c52, 0x0e48, 0x4750, [0xba, 0x9d, 0x1a, 0x41, 0x13, 0x98, 0x18, 0x47]) { 6 history() -> History; }
    History(0x5caddc63, 0x01d3, 0x4c97, [0x98, 0x6f, 0x05, 0x33, 0x48, 0x3f, 0xee, 0x14]) { 8 remove(tag: &Text, group: &Text, app: &Text); }
    Notifier(0x75927b93, 0x03f3, 0x41ec, [0x91, 0xd3, 0x6e, 0x5b, 0xac, 0x1b, 0x38, 0xe7]) { 6 show(t: &Toast); 8 setting() -> u32; 9 add(t: &Later); 10 remove(t: &Later); 11 to_come() -> Several; }
    Several(0xba0aff1f, 0x6a8a, 0x5a7e, [0xa9, 0xf7, 0x50, 0x5b, 0x62, 0x66, 0xa4, 0x36]) { 6 get(i: u32) -> Later; 7 count() -> u32; }
    ToastMaker(0x04124b20, 0x82c6, 0x4229, [0xb1, 0x09, 0xfd, 0x9e, 0xd4, 0x66, 0x2b, 0x53]) { 6 make(d: &Document) -> Toast; }
    Toast(0x997e2675, 0x059e, 0x4e60, [0x8b, 0x06, 0x17, 0x60, 0x91, 0x7c, 0x8b, 0x80]) { 7 ends(at: &Moment); }
    Past(0x3bc3d253, 0x2f31, 0x4092, [0x91, 0x29, 0x8a, 0xd5, 0xab, 0xf0, 0x67, 0xda]) { 7 of(app: &Text) -> Shown; }
    Shown(0, 0, 0, [0; 8]) { 6 get(i: u32) -> Toast; 7 count() -> u32; }
    Toast2(0x9dfb9fd1, 0x143a, 0x490e, [0x90, 0xbf, 0xb9, 0xfb, 0xa7, 0x13, 0x2d, 0xe7]) { 6 tag(t: &Text); 7 tagged() -> Text; 8 group(t: &Text); 10 quiet(on: u32); }
    LaterMaker(0xe7bed191, 0x0bb9, 0x4189, [0x83, 0x94, 0x31, 0x76, 0x1b, 0x47, 0x6f, 0xd7]) { 6 make(d: &Document, at: i64) -> Later; }
    Later(0x79f577f8, 0x0de7, 0x48cd, [0x97, 0x40, 0x9b, 0x37, 0x04, 0x90, 0xc8, 0x38]) { 6 content() -> Document; 7 at() -> i64; 10 name(t: &Text); 11 named() -> Text; }
    Later2(0xa66ea09c, 0x31b4, 0x43b0, [0xb5, 0xdd, 0x7a, 0x40, 0xe8, 0x53, 0x63, 0xb1]) { 6 tag(t: &Text); 7 tagged() -> Text; 8 group(t: &Text); }
    Later4(0x1d4761fd, 0xbdef, 0x4e4a, [0x96, 0xbe, 0x01, 0x01, 0x36, 0x9b, 0x58, 0xd2]) { 7 ends(at: &Moment); }
    Values(0x629bdbc8, 0xd932, 0x4ff4, [0x96, 0xb9, 0x8d, 0x96, 0xc5, 0xc1, 0xe8, 0x58]) { 21 moment(at: i64) -> Moment; }
    Moment(0x5541d8a7, 0x497c, 0x5aa4, [0x86, 0xfc, 0x77, 0x13, 0xad, 0xbf, 0x2a, 0x2c]) {}
}
const MANAGER: &str = "Windows.UI.Notifications.ToastNotificationManager";
const GROUP: &str = "carb";
fn digits(n: u32) -> String { let mut s = String::new(); Out(&mut s).num(n); s }
fn number(n: u32) -> Text { Text::new(&digits(n)) }
/// Windows never forgets an app it has shown something of, whatever is taken out of the registry. So every version of this
/// file is an app of its own: a new one is a stranger to the system, and one that has passed leaves no more traces.
#[cfg(test)]
fn app() -> [&'static str; 2] {
    extern crate std;
    use std::{hash::{DefaultHasher, Hash, Hasher}, sync::LazyLock};
    static ID: LazyLock<String> = LazyLock::new(|| { let mut h = DefaultHasher::new(); include_str!("windows.rs").hash(&mut h); std::format!("carb.trial.{:x}", h.finish()) });
    ["carb", &ID]
}
fn us() -> Text { Text::new(app()[1]) }
fn notifier() -> Option<Notifier> { rt::factory::<Manager>(MANAGER)?.notifier(&us()) }

/// The system shows notices only of a program it knows, and opens it by an address. Said anew each time, for the file may
/// lie elsewhere now; who shows nothing writes nothing.
fn known() {
    let icon = carb_windows::picture().and_then(|a| once("app", a.mark(), "icon.png", || carb_image::png(&Drawing::art(a, 96, 96))));
    knows(icon.as_deref())
}
fn knows(icon: Option<&str>) {
    let [name, id] = app();
    register(&one(&["Software\\Classes\\AppUserModelId\\", id]), "DisplayName", name);
    if let Some(p) = icon { register(&one(&["Software\\Classes\\AppUserModelId\\", id]), "IconUri", p) }
    answers(id);
    key(true);
}
/// What is to come of an app that has never shown anything, Windows throws away when its time comes. So the first one it
/// gets is quiet and over already: nobody sees it.
fn met(us: &Notifier) -> Option<()> {
    if us.setting().is_some() { return None }
    let t = toast(&document(0, ["", ""], None, None, (0, ""), false)?)?;
    rt::to::<Toast2>(&t)?.quiet(1)?;
    t.ends(&moment_object(moment() - SECOND)?)?;
    us.show(&t)
}
fn toast(d: &Document) -> Option<Toast> { rt::factory::<ToastMaker>("Windows.UI.Notifications.ToastNotification")?.make(d) }
pub fn open() { ear(&EAR); turn(|| { anew(); clean(); }) }
/// The clock was set, or the person is in another country.
static EAR: Ear = Ear::new(|_, m, _, _| { if m == 0x001e { turn(anew) } None });
/// The pictures of those that are neither to come nor to be seen any more.
fn clean() -> Option<()> {
    let mut still = tags()?;
    each(|_, l| { still.add(rt::to::<Later2>(&l)?.tagged()?.string()); Some(()) });
    let dir = home()?;
    for f in dir.within() { if f.strip_prefix("notice-").and_then(|f| f.strip_suffix(".png")).is_some_and(|id| still.iter().all(|s| s != id)) { dir.and("\\").and(&f).remove() } }
    Some(())
}
/// Of all that lie where the person finds them.
fn tags() -> Option<Vec<String>> {
    let all = rt::to::<Past>(&rt::factory::<Manager2>(MANAGER)?.history()?)?.of(&us())?;
    Some(carb::gather((0..all.count()?).filter_map(|i| Some(rt::to::<Toast2>(&all.get(i)?)?.tagged()?.string()))))
}
fn picture(id: u32) -> Option<Path> { place(&one(&["notice-", &digits(id), ".png"])) }
/// The person may be in another country by now: a day and its minute are another moment there. What is said at its end moves with it.
fn anew() {
    let mut moved = Vec::new();
    each(|_, l| {
        known();
        let [day, minute, _] = when(&l.named()?.string())?;
        let by = moment_of(day, minute) - l.at()?;
        if by != 0 && l.at()? + by > moment() { moved.add((rt::to::<Later2>(&l)?.tagged()?.string(), by)) }
        Some(())
    });
    each(|n, l| { let tag = rt::to::<Later2>(&l)?.tagged()?.string(); moves(n, &l, moved.iter().find(|m| m.0 == tag)?.1) });
}
/// The new one first: if the system does not take it, the old one is still there.
fn moves(n: &Notifier, l: &Later, by: i64) -> Option<()> {
    let new = later(&l.content()?, l.at()? + by, l.named()?, &rt::to::<Later2>(l)?.tagged()?)?;
    if let Some([_, _, lasts]) = when(&l.named()?.string()) && lasts > 0 && let Some(l) = rt::to::<Later4>(&new) { l.ends(&moment_object(new.at()? + lasts as i64 * SECOND)?)? }
    n.add(&new)?;
    n.remove(l)
}
/// All that is to come.
fn each(mut f: impl FnMut(&Notifier, Later) -> Option<()>) {
    let Some(n) = notifier() else { return };
    // each asks for the list anew: it is a copy, and `f` may take one out
    let Some(all) = n.to_come() else { return };
    for i in 0..all.count().unwrap_or(0) { if let Some(l) = all.get(i) { f(&n, l); } }
}
/// The name of a notice for a day and a minute of it says both, and how long it lasts if it goes away by itself: of what is planned the
/// system does not say that. At most 16 letters.
fn name(id: u32, w: When, lasts: u32) -> Text {
    fn hex(t: &mut String, n: u32) { if n > 15 { hex(t, n >> 4) } t.add(char::from_digit(n & 15, 16).unwrap_or('0')); }
    let mut s = String::new();
    if let When::At(d, m) = w { hex(&mut s, (d.min(180_000) * 1440 + m) & 0x0fff_ffff); s.add('+'); hex(&mut s, lasts) } else { hex(&mut s, id) }
    Text::new(&s)
}
fn when(name: &str) -> Option<[u32; 3]> { let (at, lasts) = name.split_once('+')?; let [n, lasts] = [u32::from_str_radix(at, 16).ok()?, u32::from_str_radix(lasts, 16).ok()?]; Some([n / 1440, n % 1440, lasts]) }
fn later(d: &Document, at: i64, name: Text, tag: &Text) -> Option<Later> {
    let l = rt::factory::<LaterMaker>("Windows.UI.Notifications.ScheduledToastNotification")?.make(d, at)?;
    l.name(&name)?;
    let l2 = rt::to::<Later2>(&l)?;
    l2.tag(tag)?;
    l2.group(&Text::new(GROUP))?;
    Some(l)
}
fn moment_object(at: i64) -> Option<Moment> { rt::factory::<Values>("Windows.Foundation.PropertyValue")?.moment(at) }

pub fn show(n: &Notice<'_>) {
    let (id, when, lasts, full, rings, drawn) = (n.id, n.when, n.lasts, n.full, n.rings, n.picture.map(carb_image::png));
    let words = [n.title, n.text, n.end, n.sign].map(|t| one(&[t]));
    turn(move || {
        let [title, text, end, sign] = words.each_ref().map(String::as_str);
        // what the system does not take the person will not see: that is the same as not allowed
        if shows(&Notice { id, title, text, when, lasts, end, full, sign, rings, ink: 0, picture: None }, drawn.as_deref()).is_none() { says(false) }
    })
}
fn shows(n: &Notice<'_>, drawn: Option<&[u8]>) -> Option<()> {
    known();
    met(&notifier()?);
    hides(n.id);
    let picture = drawn.and_then(|b| picture(n.id).filter(|p| p.put(b))).map(|p| p.text());
    let (now, tag, us) = (moment(), number(n.id), notifier()?);
    let at = match n.when { When::In(s) => now + s as i64 * SECOND, When::At(d, m) => moment_of(d, m) };
    let over = at.max(now) + n.lasts as i64 * SECOND;
    let first = document(n.id, [n.title, n.text], picture.as_deref(), (n.lasts > 0).then_some(over), (n.full, n.sign), n.rings && n.lasts == 0)?;
    // what goes away by itself says when to the system
    let ends = if n.lasts > 0 && n.end.is_empty() { moment_object(over) } else { None };
    if at > now {
        let l = later(&first, at, name(n.id, n.when, if ends.is_some() { n.lasts } else { 0 }), &tag)?;
        if let (Some(l), Some(e)) = (rt::to::<Later4>(&l), &ends) { l.ends(e)?; }
        us.add(&l)?;
    } else {
        let t = toast(&first)?;
        let t2 = rt::to::<Toast2>(&t)?;
        t2.tag(&tag)?;
        t2.group(&Text::new(GROUP))?;
        if let Some(e) = &ends { t.ends(e)?; }
        us.show(&t)?;
    }
    if n.lasts > 0 && !n.end.is_empty() { us.add(&later(&document(n.id, [n.title, n.end], picture.as_deref(), None, (0, ""), n.rings)?, over, name(n.id, When::In(0), 0), &tag)?)?; }
    Some(())
}
fn document(id: u32, says: [&str; 2], picture: Option<&str>, until: Option<i64>, ring: (u8, &str), rings: bool) -> Option<Document> {
    let d = rt::make::<Source>("Windows.Data.Xml.Dom.XmlDocument")?;
    d.load(&Text::new(&written(id, says, picture, until, ring, rings)))?;
    rt::to(&d)
}
/// Of more than 5 KB Windows says nothing and shows nothing: so each text has its share, and four lines of it are seen.
fn written(id: u32, [title, words]: [&str; 2], picture: Option<&str>, until: Option<i64>, (full, sign): (u8, &str), rings: bool) -> String {
    let mut s = String::new();
    s.add("<toast ");
    if rings { s.add("scenario=\"alarm\" "); }
    s.add("activationType=\"protocol\" launch=\"");
    plain(&mut s, app()[1], 200);
    Out(&mut s).str(":").num(key(false)).str(":").num(id).str("\"><visual><binding template=\"ToastGeneric\"><text>");
    plain(&mut s, title, 700);
    s.add("</text><text>");
    plain(&mut s, words, 2200);
    s.add("</text>");
    if let Some(at) = until { let (h, m) = clock(at); Out(&mut s).str("<text placement=\"attribution\">→ ").two(h).str(":").two(m).str("</text>"); }
    // hundredths, as a part of one
    if !sign.is_empty() { Out(&mut s).str("<progress status=\"\" value=\"").num((full / 100) as u32).str(".").two((full % 100) as u32).str("\" valueStringOverride=\""); plain(&mut s, sign, 100); s.add("\"/>"); }
    if let Some(p) = picture { s.add("<image placement=\"hero\" src=\"file:///"); for c in p.chars() { match c { '%' => s.add("%25"), '#' => s.add("%23"), c => plain(&mut s, c.encode_utf8(&mut [0; 4]), 1000) } } s.add("\"/>"); }
    s.add("</binding></visual>");
    // both words are of the system, and so is what comes of them
    if rings { s.add("<audio src=\"ms-winsoundevent:Notification.Looping.Alarm\" loop=\"true\"/><actions><action activationType=\"system\" arguments=\"snooze\" content=\"\"/><action activationType=\"system\" arguments=\"dismiss\" content=\"\"/></actions>"); }
    s.add("</toast>");
    s
}
/// As a text of XML, no more than so many bytes.
fn plain(to: &mut String, s: &str, most: usize) {
    let end = to.len() + most;
    for c in s.chars() { if to.len() + 6 > end { return } match c { '&' => to.add("&amp;"), '<' => to.add("&lt;"), '>' => to.add("&gt;"), '"' => to.add("&quot;"), c if c < ' ' => to.add(' '), c => to.add(c) }; }
}
pub fn hide(id: u32) { turn(move || { hides(id); if let Some(p) = picture(id) { p.remove() } }) }
fn hides(id: u32) {
    let tag = digits(id);
    each(|n, l| { if rt::to::<Later2>(&l)?.tagged()?.string() == tag { n.remove(&l)?; } Some(()) });
    if let Some(h) = rt::factory::<Manager2>(MANAGER).and_then(|m| m.history()) { h.remove(&Text::new(&tag), &Text::new(GROUP), &us()); }
}
static YES: AtomicBool = AtomicBool::new(true);
fn says(yes: bool) { if YES.swap(yes, Relaxed) != yes { news() } }
/// What the person has decided, asked anew when the window comes back.
pub fn allowed() -> bool {
    static ASKED: Every = Every::new();
    // before the first one the system does not know the app, and nobody has said no
    if ASKED.is_back() { turn(|| says(notifier().is_some_and(|n| n.setting().is_none_or(|s| s == 0)))) }
    YES.load(Relaxed)
}
pub fn ask() { visit("ms-settings:notifications".into()) }

#[test]
fn a_name_says_the_day_and_the_minute_and_a_text_stays_a_text() {
    rt::begin();
    let of = |w| name(u32::MAX, w, u32::MAX).string();
    assert_eq!((of(When::In(5)), when(&of(When::In(5)))), ("ffffffff".into(), None));
    for (d, m) in [(0, 0), (20_449, 1439), (180_000, 1)] { let n = of(When::At(d, m)); assert!(n.len() <= 16 && when(&n) == Some([d, m, u32::MAX]), "{n}") }
    let at = moment_of(20_449, 540);
    assert_eq!(clock(at), (9, 0), "by the clock of this place");
    let long = "\"".repeat(1000);
    let most = written(u32::MAX, [&long; 2], Some(&"щ".repeat(500)), Some(at), (100, &long), true);
    assert!(most.len() < 5000 && most.ends_with("</toast>"), "Windows shows no notice of {} bytes", most.len());
    let d = document(7, ["<b> & \"c\"", "д\u{1}"], Some("C:\\x y\\#1.png"), Some(at), (7, "7 &"), true).expect("the system reads it");
    let l = later(&d, moment() + 365 * 86400 * SECOND, name(7, When::At(20_449, 540), 0), &number(7)).expect("the system takes it");
    assert_eq!((l.named().expect("a name").string().as_str(), rt::to::<Later2>(&l).and_then(|l| l.tagged()).expect("a tag").string().as_str()), ("1c153bc+0", "7"));
    assert!(moment_object(at).is_some_and(|m| rt::to::<Later4>(&l).and_then(|l| l.ends(&m)).is_some()), "it goes away by itself");
}
/// The system keeps what is to come, shows it when its time comes, even if it is the first of an app, and gives it up when
/// asked. All of it is quiet: it goes where the notices lie, nothing comes up on the screen, and is taken away at once.
#[test]
fn what_is_to_come_comes() {
    extern crate std;
    use std::{process::Command, thread::sleep, time::Duration};
    objects! {
        Quiet(0xa66ea09c, 0x31b4, 0x43b0, [0xb5, 0xdd, 0x7a, 0x40, 0xe8, 0x53, 0x63, 0xb1]) { 10 quiet(on: u32); }
    }
    // the system knows apps by name, and this one is the same in every run: one at a time on this machine
    let _turn = std::fs::File::create(std::env::temp_dir().join("carb-notice")).and_then(|f| f.lock().map(|()| f)).expect("a turn");
    // an app the system has never seen
    let forget = || for k in ["Classes\\AppUserModelId", "Classes", "Microsoft\\Windows\\CurrentVersion\\Notifications\\Settings", "Microsoft\\Windows\\CurrentVersion\\PushNotifications\\Backup"] {
        let _ = Command::new("reg").args(["delete", &std::format!("HKCU\\Software\\{k}\\{}", app()[1]), "/f"]).output();
    };
    forget();
    rt::begin();
    anew();
    let n = notifier().expect("the system shows notices");
    // this one, and not the quiet one `met` sends before it
    let came = || tags().expect("the system says what has come").iter().filter(|t| *t == "7").count();
    let first = || n.to_come().expect("the system says what is to come").get(0);
    hides(7);
    // so long that it is made quiet before it comes, however much else the computer has to do
    shows(&Notice::new(7, "a", "b").ring(7, "7 %").after(20), None);
    let mine = key(false);
    knows(Some("C:\\a b\\icon.png"));
    let said = Command::new("reg").args(["query", &std::format!("HKCU\\Software\\Classes\\AppUserModelId\\{}", app()[1]), "/v", "IconUri"]).output().expect("the registry").stdout;
    assert!(std::string::String::from_utf8_lossy(&said).trim_end().ends_with("C:\\a b\\icon.png"), "the system does not know the picture of the app");
    assert!(mine != 0 && mine == key(false), "what is to come has another key than the app: {mine}");
    let l = first().expect("the system keeps it");
    n.remove(&l).and_then(|()| rt::to::<Quiet>(&l)?.quiet(1)).and_then(|()| n.add(&l)).expect("the same, but quiet");
    let due = l.at().expect("its time");
    while came() == 0 && moment() < due + 20 * SECOND { sleep(Duration::from_millis(50)) }
    let (is, early) = (came(), (due - moment()).max(0) / (SECOND / 1000));
    hides(7);
    let gone = came();
    let day = (moment() / SECOND - 11_644_473_600) as u32 / 86400 + 365;
    // as long as they come here, and each letter of them is five in the file
    let long = "&".repeat(1000);
    shows(&Notice::new(7, &long, &long).ring(7, &long).rings().at(day, 540), None);
    let far = first().and_then(|l| Some((when(&l.named()?.string())?, clock(l.at()?))));
    hides(7);
    let left = first().is_some();
    // planned at another place, three hours away: the first and what is said at its end, and one that goes away by itself
    shows(&Notice::new(7, "a", "b").lasts(600, "c").at(day, 540), None);
    shows(&Notice::new(8, "a", "b").lasts(600, "").at(day, 540), None);
    each(|n, l| moves(n, &l, -3 * 3600 * SECOND));
    let plan = || {
        let mut all = Vec::new();
        each(|_, l| { all.push((rt::to::<Later2>(&l)?.tagged()?.string(), clock(l.at()?), when(&l.named()?.string()).map_or(0, |w| w[2]))); Some(()) });
        all.sort();
        all
    };
    let there = plan();
    anew();
    let here = plan();
    hides(7);
    hides(8);
    forget();
    let want = |h| [("7".into(), (h, 0), 0), ("7".into(), (h, 10), 0), ("8".into(), (h, 0), 600)];
    assert_eq!((there, here), (want(6).to_vec(), want(9).to_vec()), "what was planned at another place");
    assert_eq!((is, early, gone), (1, 0, 0), "the first of an app comes, and not so many milliseconds before its time");
    assert_eq!((far, left), (Some(([day, 540, 0], (9, 0))), false));
}
