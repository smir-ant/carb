//! The polygon: every ability of carb on one page, each to be tried with one's own hands. What this system cannot do says so.
#![forbid(unsafe_code)]
use crate::{forms::{self, Form, Set}, kept::{Is, Kept}, list::{self, Do, List}, say::Say, year::{date, year}};
use carb::{Art, Act, Acts, Align, App, Build, Canvas, DAY, Drawing, Grow, Inside, Len::*, Look, Made, Many, Out, Pen, Rect, Role::{self, *}, Trace, minute};
use carb::about::{About, Net};
use carb::awake::Awake;
use carb::bright::Bright;
use carb::corner::Corner;
use carb::full::Full;
use carb::turn::{Turn, Way};
use carb::veil::Veil;
use carb::buzz::{Buzz, Still};
use carb::calendar::{Calendar, Event};
use carb::camera::{Camera, Side};
use carb::code::Code;
use carb::form::{self as form, button, main};
use carb::files::{File, Files, How, Pick};
use carb::image::Images;
use carb::ink::{Ink, Nib};
use carb::link::Links;
use carb::lock::{Lock, Said};
use carb::login::Login;
use carb::nfc::{Kind as Tagged, Nfc, Tag};
use carb::notice::{Notice, Notices};
use carb::pad::{Button, Held, Pad};
use carb::people::{People, Person};
use carb::place::{Place, metres};
use carb::print::{Print, Size, pdf};
use carb::secret::Secret;
use carb::sense::{Read, Sense, What};
use carb::share::Share;
use carb::shortcut::{Opened, Shortcut, Shortcuts};
use carb::mic::Mic;
use carb::play::Player;
use carb::sound::{Note, Sound, Wave};
use carb::steps::Steps;
use carb::store::{Keeps, Store, Trouble};
use carb::tile::{Does, Tile};
use carb::torch::Torch;
use carb::tray::{Entry, Sign, Tray};
use carb::widget::{Clock, Widget, clock};
use carb::words::{Speaks, all, choice, flag, say};
use zone::Zone;
extern crate alloc;
use alloc::{borrow::Cow, string::String, vec::Vec};

static SHORTCUTS: Shortcuts = Shortcuts::new(&crate::look::LOOK, &[Shortcut::new(1, all!(Say.note), &PEN), Shortcut::new(2, all!(Say.alarm), &BELL_SIGN)]);
static TRAY: Tray = Tray::new(&[Entry::opens(1, all!(Say.note)), Entry::quiet(2, all!(Say.add_one))], all!(Say.quit));
pub static PEN: Art = carb::art!(24, "M5 19 5 15 13 7 17 11 9 19ZM14 6 16 4 20 8 18 10Z");
pub static BELL_SIGN: Art = carb::art!(24, "M12 3 15 5 17 9 17 14 20 17 4 17 7 14 7 9 9 5ZM10 18 14 18 13 21 11 21Z");

/// What the page takes of the system. `default()`: nothing of it is real, for the laws and for the proof.
#[derive(Default)]
pub struct Parts { pub notices: Notices, pub widget: Widget, pub torch: Torch, pub sense: Sense, pub steps: Steps, pub lock: Lock, pub sound: Sound, pub mic: Mic, pub player: Player, pub buzz: Buzz, pub place: Place, pub about: About, pub nfc: Nfc, pub files: Files, pub images: Images, pub share: Share, pub awake: Awake, pub camera: Camera, pub shortcuts: Opened, pub print: Print, pub tray: Sign, pub tile: Tile, pub links: Links, pub login: Login, pub full: Full, pub bright: Bright, pub turn: Turn, pub veil: Veil, pub corner: Corner, pub secret: Secret, pub pad: Pad, pub people: People, pub calendar: Calendar, pub zone: Zone }
/// What the person has chosen, or what the system speaks.
fn spoken(store: &Store, about: &About) -> Say { Say::pick(&[store.one(Is::language), &about.language()]) }
impl Parts { pub fn open(store: &Store) -> Parts { let (camera, about) = (Camera::open(), About::open()); camera.each(carb::code::see); Parts { notices: Notices::open(), widget: Widget::open(), torch: Torch::open(), sense: Sense::open(), steps: Steps::open(), lock: Lock::open(), sound: Sound::open(), mic: Mic::open(), player: Player::open(), buzz: Buzz::open(), place: Place::open(), nfc: Nfc::open(), files: Files::open(), images: Images::open(), share: Share::open(), awake: Awake::open(), camera, shortcuts: SHORTCUTS.open(spoken(store, &about).at()), about, print: Print::open(), tray: TRAY.open(), tile: Tile::open(), links: Links::open(carb::link::scheme!()), login: Login::open(), full: Full::open(), bright: Bright::open(), turn: Turn::open(), veil: Veil::open(), corner: Corner::open(), secret: Secret::open(), pad: Pad::open(), people: People::open(), calendar: Calendar::open(), zone: Zone::open() } } }
pub struct Page { pub(crate) form: Form, pub(crate) list: List, pub(crate) store: Store, parts: Parts, speaks: Say, done: [u32; 3], pub(crate) today: u32, system_dark: bool, /** the cards that are open, a bit for each */ pub(crate) open: u32, /** the window over the page; its last one is still seen while it goes */ over: Option<Over>, /** the minute of the day that is chosen for the alarm */ pick: u32, /** the note while it is written anew */ draft: String, /** what is to be written on the next tag waits for it, or stands there */ wish: Wish, /** how far the bar is, of four */ step: u8, /** the notice that was tapped */ opened: Option<u32>, /** what was held to the phone last */ tag: Option<Tag>, /** the picture that the person has given; none: the one drawn here */ photo: Option<Drawing>, /** the last file was none */ odd: bool, /** in what zone of time this machine is */ zone: String, /** the camera looks at the person */ selfie: bool, /** its light is on */ lamp: bool, /** the last photo: its number while it is read, its file, and how it looks */ shot: (u32, Vec<u8>, Option<Drawing>), /** the code that was before the camera last */ seen: Option<Code>, /** what the note says, as a code */ code: Option<Drawing>, /** that of the address of the page */ address: Option<Drawing>, /** what stood in the address it was opened by */ by_link: String, /** as bright as can be, in no picture, turned so */ bright: bool, veil: bool, way: Option<Way>, /** when it went to the corner, in seconds */ since: u32, /** what the system had kept */ told: String, person: Option<Person>, ink: Ink, /** which of the four it draws with */ nib: u8 }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Over { Glass, Alarm, Write, Note, Link, /** the languages */ Speak }
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wish { No, Waits, Refused, Done }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Msg { /** what is chosen with the elements */ Set(Set), /** what is done to the list */ List(Do), Tap, Double, Hold, Theme, /** the language, by its place among them */ Speak(u8), Tray, Login, /** a press on the tile opens the note, or not */ TileDoes(bool), PutTile, /** as a code, or no longer */ Address, SendAddress, Count, Less, /** so many */ Times(u32), /** the note as it is written now */ Keep, /** in so many seconds */ Notice(u32), Picture, Counts, Share, /** opens a window over the page, and closes it */ Over(Over), Shut, /** the alarm: at the time chosen, in ten seconds, not at all */ Alarm, Soon, Calm, /** the time of the alarm: so much later, or so many minutes from now */ Shift(i32), From(u32), Hide, Allow, Offer, Timer, Watch, Stop, Torch, Ask, /** opens a card, or closes it */ Open(u8), Step, Bell, Chord, Quiet, /** a recording begins, or ends and can be heard */ Record, Melody, Film, Play, /** to so many hundredths of it */ Seek(u8), Tick, Buzz, Walk, Where, Map, Tags, Write, Unwrite, Pick, Save, Send, Site, /** this card: what is carried says so */ Card(u8), /** the one at this place goes to the first */ Up(u8), /** the first one goes before the other, or after it */ Sort(u8, u8, bool), Throw(u8), Cards, /** the camera: ask for it, the other side, a photo, its light, keep the photo */ Camera, Side, Snap, Lamp, KeepShot, /** opens what the code says; shows the note as a code, or no longer */ Link, Code, /** pages, for a printer or as a file */ Print, Pdf, /** these letters of the note */ Loud(usize, usize), /** over the whole screen; as bright as can be; in no picture; turned so */ Full, Bright, Veil, Way(Option<Way>), /** to the corner of the screen, and back */ Corner, Large, /** the note goes where the system keeps secrets, comes from there, is gone there */ Hidden, Shown, Forgotten, /** one of the contacts; the note, for the calendar */ Person, Plan, /** the hand draws; with this; the last line is gone, or all of them; to another app */ Ink(Trace), Nib(u8), Unline, Blank, SendInk }

const PLAIN: u32 = 1;
const DRAWN: u32 = 2;
const COUNTS: u32 = 3;
const SHARE: u32 = 4;
const ALARM: u32 = 5;
/// How long the clocks here run.
const MINUTE: u32 = 60;
impl Page {
    pub fn new(store: Store, parts: Parts) -> Page { let speaks = spoken(&store, &parts.about); let mut p = Page { form: Form::default(), list: List::default(), store, parts, speaks, done: [0; 3], today: 0, system_dark: false, open: 1 << NOTICES | 1 << WIDGET, over: None, pick: 0, draft: String::new(), wish: Wish::No, step: 1, opened: None, tag: None, photo: None, odd: false, zone: String::new(), selfie: true, lamp: false, shot: (0, Vec::new(), None), seen: None, code: None, address: None, by_link: String::new(), bright: false, veil: false, way: None, since: 0, told: String::new(), person: None, ink: Ink::new([4, 3], 0xff_ff_ff), nib: 0 }; p.listen(); p }
    pub(crate) fn say(&self) -> Say { self.speaks }
    /// The person may tell the system that another language at any time.
    fn listen(&mut self) {
        let say = spoken(&self.store, &self.parts.about);
        if say != self.speaks { self.speaks = say; self.parts.shortcuts.speaks(say.at()) }
        self.parts.tray.keep(say.at(), self.store.one(Is::tray));
        if self.store.one(Is::tile) { self.parts.tile.keep(say.note(), Does::Opens) } else { self.parts.tile.keep(say.stopwatch(), Does::Is(self.runs())) }
    }
    /// The stopwatch of the widget.
    fn runs(&self) -> bool { self.store.one(Is::until) != 0 && !self.store.one(Is::down) }
    /// The address that opens the page with the note.
    fn address(&self) -> String { self.parts.links.to(self.store.one(Is::note)) }
    fn alarm(&self) -> Notice<'_> { Notice::new(ALARM, self.say().alarm(), self.say().rings_until()).rings() }
    /// The cards, in the order the person has given them.
    fn cards(&self) -> &[u8] { match self.store.one(Is::cards).as_bytes() { [] => b"01234567", b"-" => &[], all => all } }
    fn sort(&mut self, to: impl Iterator<Item = u8>) { let mut s = String::new(); for c in to { s.add(c as char); } if s.is_empty() { s.add('-'); } self.store.set(Is::cards, &s) }
    fn card(&self, n: usize) -> u8 { self.cards().get(n).map_or(0, |c| c.wrapping_sub(b'0')) }
    fn is_drawn(&self) -> bool { let at = self.store.one(Is::drawn); at != 0 && at <= self.now() }
    /// What this line of the widget is.
    fn line(&self, i: u32) -> Line { let n = self.cards().len() as u32; if i < n { Line::Card } else if i == n && self.is_drawn() { Line::View } else { Line::Ten } }
    fn is_dark(&self) -> bool { self.store.one(Is::dark).unwrap_or(self.system_dark) }
    fn now(&self) -> u32 { (self.store.now() / 1000) as u32 }
    fn on(&mut self, m: Msg) {
        match m {
            Msg::Tap | Msg::Double | Msg::Hold => if let Some(n) = self.done.get_mut(m.nth()) { *n += 1 },
            Msg::Speak(n) => if let Some(l) = Say::ALL.get(n as usize) { self.store.set(Is::language, l.tag()); self.over = None; self.listen() },
            Msg::Set(s) => self.form.on(s),
            Msg::List(d) => self.lists(d),
            Msg::Theme => { let dark = !self.is_dark(); self.store.set(Is::dark, Some(dark)) }
            Msg::Tray => { let on = !self.store.one(Is::tray); self.store.set(Is::tray, on); self.listen() }
            Msg::Login => self.parts.login.keep(self.parts.login.is() != carb::login::Is::On),
            Msg::TileDoes(note) => { self.store.set(Is::tile, note); self.listen() }
            Msg::PutTile => { self.parts.tile.offer(); }
            Msg::Address => self.address = if self.address.is_some() { None } else { carb::code::qr(&self.address()) },
            Msg::SendAddress => { let s = self.address(); self.parts.share.text(&s) }
            Msg::Count => { let n = self.store.one(Is::times); self.store.set(Is::times, n.wrapping_add(1)) }
            Msg::Times(n) => self.store.set(Is::times, n),
            Msg::Less => { let n = self.store.one(Is::times); self.store.set(Is::times, n.saturating_sub(1)) }
            Msg::Keep => { self.store.set(Is::note, &core::mem::take(&mut self.draft)); self.on(Msg::Shut) }
            Msg::Notice(s) => { let note = self.store.one(Is::note); self.parts.notices.show(&Notice::new(PLAIN, self.say().reminder(), if note.is_empty() { self.say().note_is_empty() } else { note }).after(s)) }
            Msg::Picture => {
                let d = Drawing::new(Page::look(), self.is_dark(), 720, 360, view);
                self.parts.notices.show(&Notice::new(DRAWN, self.say().picture(), self.say().picture_drawn()).after(5).picture(&d));
                let at = self.now() + 5;
                self.store.set(Is::drawn, at);
            }
            Msg::Counts => self.parts.notices.show(&Notice::new(COUNTS, self.say().pay_in_time(), self.say().order_waits()).lasts(MINUTE, self.say().order_gone()).ink(0xF0_50_50)),
            Msg::Share => self.parts.notices.show(&Notice::new(SHARE, self.say().download(), self.say().little_left()).ring(72, "72 %")),
            Msg::Over(o) => {
                self.over = Some(o);
                match o { Over::Alarm => self.on(Msg::From(2)), Over::Note => { self.draft.clear(); self.draft.add(self.store.one(Is::note)); } _ => {} }
            }
            Msg::Shut => { (self.over, self.list.writes) = (None, false); self.on(Msg::Unwrite) }
            Msg::Shift(by) => self.pick = (self.pick as i32 + by).rem_euclid(DAY as i32) as u32,
            Msg::From(n) => self.pick = (minute() + n) % DAY,
            Msg::Alarm => { let at = self.picked(); self.parts.notices.show(&self.alarm().at(at / DAY, at % DAY)); self.store.set(Is::rings, at); self.over = None }
            // so many seconds of this minute are gone
            Msg::Soon => { self.parts.notices.show(&self.alarm().after(10)); let at = minute() + (self.now() % 60 + 10) / 60; self.store.set(Is::rings, at); self.over = None }
            Msg::Calm => { self.parts.notices.hide(ALARM); self.store.set(Is::rings, 0) }
            Msg::Hide => { self.store.set(Is::rings, 0); for id in [PLAIN, DRAWN, COUNTS, SHARE, ALARM] { self.parts.notices.hide(id) } }
            Msg::Allow => self.parts.notices.ask(),
            Msg::Offer => { self.parts.widget.offer(); }
            Msg::Timer | Msg::Watch => { let at = self.now() + if m == Msg::Timer { MINUTE } else { 0 }; self.store.set(Is::until, at); self.store.set(Is::down, m == Msg::Timer); self.listen() }
            Msg::Stop => { self.store.set(Is::until, 0); self.listen() }
            Msg::Full => { let on = self.parts.full.is() == Some(false); self.parts.full.set(on) }
            Msg::Corner => { self.since = self.now(); self.parts.corner.go(240, 120) }
            Msg::Large => self.parts.corner.back(),
            Msg::Hidden => { self.told.clear(); self.parts.secret.keep(SECRET_IS, noted(&self.store).as_bytes()) }
            Msg::Shown => self.parts.secret.ask(SECRET_IS),
            Msg::Forgotten => { self.told.clear(); self.parts.secret.forget(SECRET_IS) }
            Msg::Person => self.parts.people.ask(carb::people::What::Phone),
            Msg::Plan => self.parts.calendar.add(&Event { title: noted(&self.store), day: self.today + 1, minute: 9 * 60, minutes: 30, ..Event::default() }),
            Msg::Ink(t) => { let (ink, wide) = [(Some(0x1b_1b_1f), 8), (Some(0x2f_5b_ea), 8), (Some(0xe0_40_40), 8), (None, 48)].get(self.nib as usize).copied().unwrap_or((None, 48)); self.ink.trace(t, Nib { ink, wide }) }
            Msg::Nib(n) => self.nib = n,
            Msg::Unline => self.ink.undo(),
            Msg::Blank => self.ink.clear(),
            Msg::SendInk => { let b = carb::image::png(self.ink.see()); self.parts.share.file("drawing.png", "image/png", &b) }
            Msg::Bright => self.bright = !self.bright,
            Msg::Veil => self.veil = !self.veil,
            Msg::Way(w) => self.way = w,
            Msg::Torch => { let on = self.parts.torch.is_on() != Some(true); self.parts.torch.set(on) }
            Msg::Open(n) => self.open ^= 1 << (n % 32),
            Msg::Step => self.step = (self.step + 1) % 5,
            Msg::Bell => self.parts.sound.play(&BELL),
            Msg::Chord => for w in &CHORD { self.parts.sound.play(w) },
            Msg::Quiet => { self.parts.sound.stop(); self.parts.buzz.stop() }
            Msg::Record => if self.parts.mic.kept().is_none() { self.parts.player.go(false); self.parts.mic.record() } else if let Some(wav) = self.parts.mic.end() { self.plays(wav, self.say().recording(), false) },
            Msg::Melody => self.plays(melody(), self.say().melody(), true),
            Msg::Film => self.plays(FILM, self.say().film(), true),
            Msg::Play => { let on = self.parts.player.said() != carb::play::Said::Plays; self.parts.player.go(on) }
            Msg::Seek(n) => { let [_, long] = self.parts.player.at(); self.parts.player.to(long / 100 * n as u32) }
            Msg::Tick => self.parts.buzz.tick(),
            Msg::Walk => self.parts.steps.ask(),
            Msg::Where => self.parts.place.ask(),
            Msg::Map => if let Some(at) = self.parts.place.at() {
                let mut s = String::new();
                let mut t = Out(&mut s);
                t.str("geo:");
                degrees(at.lat, ".", &mut t);
                t.str(",");
                degrees(at.lon, ".", &mut t);
                self.parts.share.show(&s);
            },
            Msg::Pick => self.parts.files.pick(Pick::Pictures),
            Msg::Save => { let b = self.png(); self.parts.files.save("carb.png", b) }
            Msg::Send => { let b = self.png(); self.parts.share.file("carb.png", "image/png", &b) }
            Msg::Site => self.parts.share.show("https://www.rust-lang.org"),
            Msg::Tags => { self.parts.nfc.ask(); self.tag = self.parts.nfc.held().or(self.tag.take()) }
            Msg::Write => { let mut s = String::new(); s.add(self.store.one(Is::note)); self.wish = Wish::Waits; self.parts.nfc.write(Some(carb::nfc::Note::Text(s))); self.held() }
            Msg::Unwrite => { self.wish = Wish::No; self.parts.nfc.write(None) }
            Msg::Buzz => self.parts.buzz.play(&[(60, 80), (60, 80), (300, 0)]),
            Msg::Ask => self.parts.lock.ask(self.say().who_is_it()),
            Msg::Card(_) => {}
            Msg::Sort(a, b, after) => if a != b {
                let (all, a, b): (Vec<u8>, _, _) = (carb::gather(self.cards().iter().copied()), a + b'0', b + b'0');
                self.sort(all.iter().filter(|c| **c != a).flat_map(|c| if *c != b { [Some(*c), None] } else if after { [Some(b), Some(a)] } else { [Some(a), Some(b)] }).flatten())
            }
            Msg::Up(n) => self.on(Msg::Sort(self.card(n as usize), self.card(0), false)),
            Msg::Throw(a) => { let all: Vec<u8> = carb::gather(self.cards().iter().copied()); self.sort(all.iter().copied().filter(|c| *c != a + b'0')) }
            Msg::Cards => self.store.set(Is::cards, ""),
            Msg::Camera => self.parts.camera.ask(),
            Msg::Print => self.parts.print.show(self.say().polygon()),
            Msg::Pdf => { let b = pdf(self, sheet, self.say().polygon(), Size::A4); self.parts.files.save("polygon.pdf", b) }
            Msg::Side => (self.selfie, self.lamp) = (!self.selfie, false),
            Msg::Snap => self.parts.camera.snap(),
            Msg::Lamp => { self.lamp = !self.lamp; self.parts.camera.light(self.lamp) }
            Msg::Link => if let Some(c) = &self.seen { self.parts.share.show(&c.text); },
            Msg::Code => self.code = if self.code.is_some() { None } else { carb::code::qr(match self.store.one(Is::note) { "" => "https://www.rust-lang.org", note => note }) },
            Msg::KeepShot => { let b = carb::gather(self.shot.1.iter().copied()); self.parts.files.save("photo.jpg", b) }
            Msg::Loud(a, b) => {
                let mut s = String::new();
                for (i, c) in self.store.one(Is::note).char_indices() { if i >= a && i < b { for c in c.to_uppercase() { s.add(c); } } else { s.add(c); } }
                self.store.set(Is::note, &s);
            }
        }
    }
}
impl Page {
    fn plays(&mut self, file: impl Into<Cow<'static, [u8]>>, name: &str, on: bool) { self.parts.player.put(file, name); self.parts.player.go(on) }
    /// The next time the clock shows what is chosen, in minutes since 1970.
    fn picked(&self) -> u32 { let now = minute(); let at = now / DAY * DAY + self.pick; if at > now { at } else { at + DAY } }
    fn held(&mut self) {
        let Some(tag) = self.parts.nfc.held() else { return };
        match tag.wrote { Some(true) => self.wish = Wish::Done, Some(false) => self.wish = Wish::Refused, None => {} }
        self.tag = Some(tag)
    }
    fn png(&self) -> Vec<u8> { match &self.photo { Some(d) => carb::image::png(d), None => carb::image::png(&Drawing::new(Page::look(), self.is_dark(), 960, 480, view)) } }
    /// What the person has picked, dropped here or sent from another app.
    pub fn came(&mut self, f: File) {
        self.odd = false;
        if f.how == How::Text { if let Ok(s) = core::str::from_utf8(&f.bytes) { self.store.set(Is::note, s) } } else { self.parts.images.read(f.bytes, (1600, 1600)); self.open |= 1 << FILES }
        self.drawn()
    }
    fn drawn(&mut self) {
        if let Some(c) = carb::code::take() { self.parts.buzz.tick(); self.seen = Some(c) }
        while let Some(file) = self.parts.camera.take() { self.shot = (self.parts.images.read(carb::gather(file.iter().copied()), (800, 800)), file, None) }
        while let Some((n, p)) = self.parts.images.take() { if n == self.shot.0 { self.shot.2 = p } else { self.odd = p.is_none(); if p.is_some() { self.photo = p } } }
    }
}
/// A ball that is thrown over a field, four seconds without a sound.
static FILM: &[u8] = include_bytes!("../film.mp4");
/// Twenty seconds of music, made here: a file of the kind WAV, 16 bit, 8000 in a second. Each note sounds like a string: it fades.
fn melody() -> Vec<u8> {
    const NOTES: [u32; 16] = [262, 330, 392, 523, 392, 330, 294, 349, 440, 587, 440, 349, 330, 392, 523, 659];
    const LONG: u32 = 10_000;
    let all = LONG * NOTES.len() as u32 * 2;
    let head = [0x4646_4952, all + 36, 0x4556_4157, 0x2074_6d66, 16, 0x0001_0001, 8000, 16_000, 0x0010_0002, 0x6174_6164, all];
    carb::gather(head.iter().flat_map(|n| n.to_le_bytes()).chain(NOTES.iter().flat_map(|hz| (0..LONG).map(move |i| {
        // the wave goes up and down in a straight line
        let at = i * hz * 256 / 8000 % 256;
        ((at.min(256 - at) as i32 - 64) * 200 * (LONG - i) as i32 / LONG as i32) as i16
    })).flat_map(i16::to_le_bytes)))
}
static BELL: Wave = Wave::notes(&[Note { hz: 1319, ms: 90 }, Note { hz: 1760, ms: 420 }]).loud(35);
/// Three waves, asked for at the same moment: each comes in after the one before, and then they sound together. As high as
/// the small speaker of a phone is loud.
static CHORD: [Wave; 3] = [Wave::notes(&[Note { hz: 1047, ms: 1600 }]).loud(30), Wave::notes(&[Note { hz: 0, ms: 350 }, Note { hz: 1319, ms: 1250 }]).loud(30), Wave::notes(&[Note { hz: 0, ms: 700 }, Note { hz: 1568, ms: 900 }]).loud(30)];
impl Msg { fn nth(self) -> usize { match self { Msg::Tap => 0, Msg::Double => 1, _ => 2 } } }

// ---- the screen -----------------------------------------------------------------------------------------------------------
pub(crate) type Ui = Build<Page, (), Msg>;
type Says = fn(&Page, (), &mut Out);
/// The cards that fold. The first two are open at the beginning.
const NOTICES: u32 = 0;
const WIDGET: u32 = 1;
const MEMORY: u32 = 2;
const TOUCHES: u32 = 3;
const SORTED: u32 = 4;
const MOTION: u32 = 5;
const SOUND: u32 = 6;
const TORCH: u32 = 7;
const LOCK: u32 = 8;
const SENSE: u32 = 9;
const PLACE: u32 = 10;
const ABOUT: u32 = 11;
const NFC: u32 = 12;
const FILES: u32 = 13;
const AWAKE: u32 = 14;
const CAMERA: u32 = 15;
const PRINT: u32 = 16;
const ELEMENTS: u32 = 17;
const LANGUAGES: u32 = 18;
const TRAY_CARD: u32 = 19;
const TILE: u32 = 20;
const LINK: u32 = 21;
const TASKS: u32 = 22;
const WINDOW: u32 = 23;
const MEDIA: u32 = 24;
/// So many there are: more do not compile, and the laws open every one.
const SECRET: u32 = 25;
const PAD: u32 = 26;
const PEOPLE: u32 = 27;
const INK: u32 = 28;
pub const CARDS: u32 = 29;
/// The note, or something in its place.
fn noted(s: &Store) -> &str { match s.one(Is::note) { "" => "polygon", n => n } }
/// What the secret is called.
const SECRET_IS: &str = "note";
fn screen(u: &mut Ui) { u.stack(|u| {
    u.scroll(|u| { u.col(|u| { u.col(|u| {
        // so high is the bar over it, however large the letters are
        bar(u, Role::Page, |u| { u.space().size(Dp(96), Dp(44)); }).pad(8, 0, 8, 0);
        u.when(|p, _| p.store.trouble().is_some(), |u| { small(u, |p, _, t| { t.str(match p.store.trouble() {
            Some(Trouble::Read) => p.say().not_read(),
            Some(Trouble::Newer) => p.say().newer(),
            _ => p.say().not_saved(),
        }); }); }).wide(Fill);
        card::<NOTICES>(u, say!(notices), |u| {
            u.row(|u| { button(u, say!(now), Msg::Notice(0)); button(u, say!(in_ten_seconds), Msg::Notice(10)); }).gap(8);
            u.row(|u| { button(u, say!(with_picture), Msg::Picture); button(u, say!(with_timer), Msg::Counts); }).gap(8);
            u.row(|u| { button(u, say!(with_share), Msg::Share); button(u, say!(remove_all), Msg::Hide); }).gap(8);
            u.row(|u| { button(u, say!(alarm), Msg::Over(Over::Alarm)); button(u, say!(permissions), Msg::Allow); }).gap(8);
            u.when(|p, _| p.store.one(Is::rings) >= minute(), |u| { u.col(|u| {
                u.text(|p, _, t| if p.parts.notices.allowed() { p.say().alarm_is(t, |t: &mut Out| when(p.say(), p.store.one(Is::rings), minute(), t)) } else { t.str(p.say().alarm_deaf()); }).wide(Fill).lines(3);
                button(u, say!(do_not_wake), Msg::Calm);
            }).gap(10); }).wide(Fill);
            small(u, |p, _, t| { t.str(if !p.parts.notices.allowed() { p.say().notices_first() } else if p.parts.notices.wait_for_us() { p.say().notices_open() } else { p.say().notices_closed() }); });
            u.when(|p, _| p.opened.is_some(), |u| { small(u, |p, _, t| { t.str(match p.opened { Some(PLAIN) => p.say().by_reminder(), Some(DRAWN) => p.say().by_picture(), Some(ALARM) => p.say().by_alarm(), Some(SHARE) => p.say().by_share(), _ => p.say().by_timer() }); }); }).wide(Fill);
        });
        card::<WIDGET>(u, say!(widget), |u| {
            small(u, |p, _, t| { t.str(if p.parts.widget.has_place() { p.say().widget_has() } else { p.say().widget_none() }); });
            u.when(|p, _| p.parts.widget.has_place(), |u| { u.col(|u| {
                button(u, say!(to_home), Msg::Offer);
                u.row(|u| { button(u, say!(timer), Msg::Timer); button(u, say!(stopwatch), Msg::Watch); button(u, say!(stop), Msg::Stop); }).gap(8);
            }).gap(10); }).wide(Fill);
            u.when(|p, _| p.parts.shortcuts.has_place(), |u| { small(u, say!(shortcuts_say)); }).wide(Fill);
        });
        card::<TASKS>(u, say!(tasks), |u| {
            small(u, say!(tasks_say));
            button(u, say!(tasks_open), Msg::List(Do::Shows(true)));
        });
        card::<TILE>(u, say!(tile), |u| {
            u.when(|p, _| p.parts.tile.has_place(), |u| { u.col(|u| {
                small(u, say!(tile_does));
                carb::form::segments(u, |p, note| p.store.one(Is::tile) == note, Msg::TileDoes, &[(false, say!(stopwatch)), (true, say!(note))]);
                u.when(|p, _| p.parts.tile.can_offer(), |u| { button(u, say!(tile_put), Msg::PutTile); });
                u.when(|p, _| !p.parts.tile.can_offer(), |u| { small(u, say!(tile_by_hand)); }).wide(Fill);
            }).gap(10); }).wide(Fill);
            small(u, |p, _, t| { t.str(if p.parts.tile.has_place() { p.say().tile_say() } else { p.say().tile_none() }); });
        });
        card::<TRAY_CARD>(u, say!(tray), |u| {
            u.when(|p, _| p.parts.tray.has_place(), |u| { carb::form::switch(u, say!(tray_keep), |p| p.store.one(Is::tray), Msg::Tray); }).wide(Fill);
            small(u, |p, _, t| { t.str(if p.parts.tray.has_place() { p.say().tray_say() } else { p.say().tray_none() }); });
            u.when(|p, _| p.parts.login.has_place(), |u| { u.col(|u| {
                carb::form::switch(u, say!(login), |p| p.parts.login.is() == carb::login::Is::On, Msg::Login);
                small(u, |p, _, t| { t.str(if p.parts.login.is() == carb::login::Is::Refused { p.say().login_refused() } else { p.say().login_say() }); });
            }); }).wide(Fill);
        });
        card::<LINK>(u, say!(link), |u| {
            small(u, say!(link_say));
            u.text(|p, _, t| { t.str(&p.address()); }).font(14, 20).wide(Fill).lines(9);
            u.row(|u| {
                button(u, |p, _, t| { t.str(if p.address.is_some() { p.say().remove_code() } else { p.say().qr_code() }); }, Msg::Address);
                u.when(|p, _| p.parts.share.can(), |u| { button(u, say!(share), Msg::SendAddress); });
            }).gap(8);
            u.when(|p, _| p.address.is_some(), |u| { u.picture(|p, _| p.address.as_ref()).wide(Fill).radius(14); }).wide(Fill);
        });
        card::<MEMORY>(u, say!(memory), |u| {
            small(u, say!(memory_say));
            note(u).menu(|p, _, m| { let (a, b) = m.picked(); if a < b { m.item(p.say().louder(), Msg::Loud(a, b)); } });
            u.row(|u| { button(u, say!(add_one), Msg::Count); u.text(|p, _, t| { t.num(p.store.one(Is::times)); }).font(22, 28).bold(); }).gap(12);
            button(u, |p, _, t| { t.str(if p.code.is_some() { p.say().remove_code() } else { p.say().qr_code() }); }, Msg::Code);
            u.when(|p, _| p.code.is_some(), |u| { u.picture(|p, _| p.code.as_ref()).wide(Fill).radius(14); }).wide(Fill);
        });
        card::<ELEMENTS>(u, say!(elements), forms::elements);
        card::<LANGUAGES>(u, say!(languages), forms::languages);
        card::<TOUCHES>(u, say!(touches), |u| {
            u.col(|u| {
                small(u, say!(touches_say));
                u.row(|u| {
                    count(u, |p, _, t| { t.num(p.done[0]); }, say!(taps));
                    count(u, |p, _, t| { t.num(p.done[1]); }, say!(doubles));
                    count(u, |p, _, t| { t.num(p.done[2]); }, say!(holds));
                }).gap(28);
            }).pad(12, 14, 12, 14).gap(8).bg(Well).radius(12).tap(Msg::Tap).double(Msg::Double).hold(Msg::Hold);
        });
        card::<SORTED>(u, say!(cards), |u| {
            small(u, say!(cards_say));
            u.stack(|u| { u.list(|p, _| p.cards().len() as u32, |p, _, i| p.card(i as usize), |u| {
                u.row(|u| {
                    u.draw(14, 14, |_, c| c as u32, |c, r, to| to.round(r, r.w, 0, paint(c)));
                    u.text(|p, c, t| p.say().card(t, c as u32 + 1)).wide(Fill);
                }).wide(Fill).min_h(48).pad(0, 14, 0, 14).gap(12).bg(Well).tap_with(Msg::Card).carry_with(Msg::Card).sorts(|to, m, after| if let Msg::Card(c) = m { Some(Msg::Sort(c, to, after)) } else { None }).menu(|p, c, m| {
                    let (first, last) = (p.card(0), p.card(p.cards().len() - 1));
                    if first != c { m.item(p.say().put_first(), Msg::Sort(c, first, false)); }
                    if last != c { m.item(p.say().put_last(), Msg::Sort(c, last, true)); }
                    m.line().item(p.say().throw_away(), Msg::Throw(c));
                });
            }); }).high(216).pad(2, 0, 2, 0);
            u.row(|u| {
                u.row(|u| { u.text(say!(throw_here)).font(14, 20).ink(Dim).wide(Fill).lines(2); }).wide(Fill).min_h(52).pad(6, 14, 6, 14).align(Align::Center).bg(Well).radius(12).takes(|_, m| if let Msg::Card(c) = m { Some(Msg::Throw(c)) } else { None });
                button(u, say!(send_back), Msg::Cards);
            }).gap(12);
        });
        card::<SECRET>(u, say!(secret), |u| {
            u.row(|u| { button(u, say!(hide_it), Msg::Hidden); button(u, say!(show_it), Msg::Shown); button(u, say!(forget_it), Msg::Forgotten); }).gap(8);
            u.when(|p, _| !p.told.is_empty(), |u| { u.text(|p, _, t| { t.str(&p.told); }).bold().wide(Fill).lines(3); }).wide(Fill);
            small(u, |p, _, t| { t.str(match p.parts.secret.said() {
                carb::secret::Said::Waits => "…", carb::secret::Said::Done => p.say().secret_done(), carb::secret::Said::Here => p.say().secret_here(), carb::secret::Said::None => p.say().secret_is_none(),
                carb::secret::Said::No => p.say().secret_no(), carb::secret::Said::Cannot | carb::secret::Said::TooLong => p.say().secret_cannot(), carb::secret::Said::Nothing => p.say().secret_say(),
            }); });
        });
        card::<PAD>(u, say!(pad), |u| {
            u.when(|p, _| p.parts.pad.held().is_some(), |u| { u.draw(300, 120, |p, _| p.parts.pad.held().unwrap_or_default(), gamepad); }).wide(Fill);
            u.when(|p, _| p.parts.pad.held().is_none(), |u| { small(u, say!(pad_say)); }).wide(Fill);
        });
        card::<PEOPLE>(u, say!(people), |u| {
            u.row(|u| { u.when(|p, _| p.parts.people.can(), |u| { button(u, say!(choose_person), Msg::Person); }); button(u, say!(to_calendar), Msg::Plan); }).gap(8);
            u.when(|p, _| p.person.is_some(), |u| { u.text(|p, _, t| if let Some(o) = &p.person { t.str(&o.name).str(" · ").str(&o.at); }).bold().wide(Fill).lines(3); }).wide(Fill);
            small(u, |p, _, t| { t.str(if p.parts.calendar.failed() { p.say().calendar_none() } else if p.parts.people.can() { p.say().people_say() } else { p.say().calendar_say() }); });
        });
        card::<INK>(u, say!(drawing), |u| {
            u.col(|u| { u.picture(|p, _| Some(p.ink.see())).wide(Fill).radius(10).traces(|_, t| Msg::Ink(t)); }).wide(Fill).pad(4, 4, 4, 4).bg(Well).radius(14);
            form::segments(u, |p, n| p.nib == n, Msg::Nib, &[(0, say!(black)), (1, say!(blue)), (2, say!(red)), (3, say!(rubber))]);
            u.when(|p, _| !p.ink.is_empty(), |u| { u.row(|u| { button(u, say!(take_back), Msg::Unline); button(u, say!(clear), Msg::Blank); button(u, say!(share), Msg::SendInk); }).gap(8); });
            small(u, say!(drawing_say));
        });
        card::<FILES>(u, say!(files), |u| {
            u.when(|p, _| p.photo.is_some(), |u| { u.picture(|p, _| p.photo.as_ref()).radius(14).wide(Fill); }).wide(Fill);
            u.when(|p, _| p.photo.is_none(), |u| { u.draw(0, 160, |_, _| false, |_, r, c| view(r, c)).wide(Fill); }).wide(Fill);
            u.row(|u| { button(u, say!(choose), Msg::Pick); button(u, say!(save), Msg::Save); }).gap(8);
            u.row(|u| { u.when(|p, _| p.parts.share.can(), |u| { button(u, say!(share), Msg::Send); }); button(u, say!(site), Msg::Site); }).gap(8);
            small(u, |p, _, t| { t.str(if p.parts.share.failed() { p.say().cannot_open() } else if p.odd { p.say().no_picture() } else { match p.parts.files.said() {
                carb::files::Said::Nothing => p.say().files_say(), carb::files::Said::Waits => p.say().waiting(), carb::files::Said::Done => p.say().is_done(),
                carb::files::Said::TooLarge => p.say().too_large(), carb::files::Said::Failed => p.say().failed(),
            } }); });
        });
        card::<MEDIA>(u, say!(media), |u| {
            u.row(|u| {
                u.when(|p, _| p.parts.mic.said() != carb::mic::Said::Cannot, |u| { button(u, |p, _, t| { t.str(if p.parts.mic.kept().is_some() { p.say().stop() } else { p.say().record() }); }, Msg::Record); });
                button(u, say!(melody), Msg::Melody);
                button(u, say!(film), Msg::Film);
            }).gap(8);
            u.when(|p, _| p.parts.mic.kept().is_some(), |u| { u.row(|u| {
                u.flow(0, 12, |p, _| p.parts.mic.loud() as i32 * 1024 / 100, filled).wide(Fill);
                u.text(|p, _, t| time(t, p.parts.mic.kept().unwrap_or(0))).font(14, 20).ink(Dim);
            }).wide(Fill).gap(12).align(Align::Center); }).wide(Fill);
            u.when(|p, _| p.parts.player.see().is_some(), |u| { u.picture(|p, _| p.parts.player.see()).wide(Fill).radius(14); }).wide(Fill);
            u.when(|p, _| matches!(p.parts.player.said(), carb::play::Said::Plays | carb::play::Said::Rests), |u| { u.col(|u| {
                form::slider(u, (0, 100), |p| { let [at, long] = p.parts.player.at(); (at / 10 * 100).checked_div(long / 10).unwrap_or(0) as i32 }, |n| Msg::Seek(n as u8));
                u.row(|u| {
                    button(u, |p, _, t| { t.str(if p.parts.player.said() == carb::play::Said::Plays { p.say().pause() } else { p.say().play() }); }, Msg::Play);
                    u.text(|p, _, t| { let [at, long] = p.parts.player.at(); time(t, at); t.str(" / "); time(t, long) }).font(14, 20).ink(Dim);
                }).gap(12).align(Align::Center);
            }).gap(10).wide(Fill); }).wide(Fill);
            small(u, |p, _, t| { t.str(match (p.parts.mic.said(), p.parts.player.said()) {
                (_, carb::play::Said::Cannot) => p.say().play_none(),
                (carb::mic::Said::No, _) => p.say().mic_off(),
                (carb::mic::Said::Busy, _) if p.parts.mic.kept().is_some() => p.say().mic_busy(),
                (carb::mic::Said::Cannot, _) => p.say().mic_none(),
                _ => p.say().media_say(),
            }); });
        });
        card::<WINDOW>(u, say!(window), |u| {
            u.row(|u| { u.when(|p, _| p.parts.full.is().is_some(), |u| { button(u, |p, _, t| { t.str(if p.parts.full.is() == Some(true) { p.say().not_whole() } else { p.say().whole_screen() }); }, Msg::Full); });
                u.when(|p, _| p.parts.corner.is().is_some(), |u| { button(u, say!(to_corner), Msg::Corner); }); }).gap(8);
            form::switch(u, say!(brightest), |p| p.bright, Msg::Bright);
            form::switch(u, say!(no_pictures), |p| p.veil, Msg::Veil);
            form::segments(u, |p, w| p.way == w, Msg::Way, &[(None, say!(as_held)), (Some(Way::Tall), say!(upright)), (Some(Way::Wide), say!(on_side))]);
            // what is wanted lasts as long as this is seen
            small(u, |p, _, t| {
                let no = [p.bright && !p.parts.bright.hold(100), p.veil && !p.parts.veil.hold(), p.way.is_some_and(|w| !p.parts.turn.hold(w))];
                t.str(if no.contains(&true) { p.say().window_none() } else { p.say().window_say() });
            });
        });
        card::<PRINT>(u, say!(printing), |u| {
            small(u, |p, _, t| { t.str(if p.parts.print.failed() { p.say().printing_none() } else { p.say().printing_say() }); });
            u.row(|u| { u.when(|p, _| p.parts.print.can(), |u| { button(u, say!(print), Msg::Print); }); button(u, say!(to_pdf), Msg::Pdf); }).gap(8);
        });
        card::<MOTION>(u, say!(motion), |u| {
            u.stack(|u| {
                u.turn(0, 132, 9000, balls).wide(Fill);
                u.row(|u| { u.text(say!(frosted)).font(18, 24).bold().lines(2); }).pad(16, 24, 16, 24).bg(Glass).radius(16).blur(10);
            }).wide(Fill).align(Align::Center);
            button(u, say!(glass_sheet), Msg::Over(Over::Glass));
            u.row(|u| {
                u.turn(28, 28, 1200, |now, r, c| { ring(r, c); let to = now * 36_000 / 1024; dot(r, sine(to), -sine(to + 9000), c) });
                small(u, say!(waiting_sign));
            }).gap(14).align(Align::Center);
            small(u, |p, _, t| p.say().progress(t, p.step as u32 * 25));
            u.flow(0, 12, |p, _| p.step as i32 * 256, filled).wide(Fill);
            button(u, |p, _, t| { t.str(if p.step < 4 { p.say().one_quarter() } else { p.say().again() }); }, Msg::Step);
        });
        card::<SOUND>(u, say!(sound), |u| {
            u.row(|u| { button(u, say!(bell), Msg::Bell); button(u, say!(three_notes), Msg::Chord); button(u, say!(stop), Msg::Quiet); }).gap(8);
            small(u, say!(sound_say));
            u.when(|p, _| p.parts.buzz.can(), |u| { u.row(|u| { button(u, say!(tick), Msg::Tick); button(u, say!(pattern), Msg::Buzz); }).gap(8); });
            small(u, |p, _, t| { t.str(match p.parts.buzz.still() {
                _ if !p.parts.buzz.can() => p.say().buzz_none(),
                None => p.say().buzz_say(),
                Some(Still::Touches) => p.say().buzz_off(),
                Some(Still::Battery) => p.say().buzz_saves(),
            }); });
        });
        card::<CAMERA>(u, say!(camera), |u| {
            u.when(|p, _| p.parts.camera.may(), |u| { u.col(|u| {
                u.stack(|u| {
                    u.picture(|p, _| p.parts.camera.see(if p.selfie { Side::Front } else { Side::Back })).full().radius(14);
                    u.draw(0, 0, |p, _| p.selfie, aim).full();
                }).wide(Fill).high(400).radius(14).bg(Well);
                u.row(|u| {
                    main(u, say!(snap), Msg::Snap);
                    u.when(|p, _| p.parts.camera.both(), |u| { button(u, |p, _, t| { t.str(if p.selfie { p.say().back_side() } else { p.say().front_side() }); }, Msg::Side); });
                    u.when(|p, _| p.parts.camera.has_light(), |u| { button(u, |p, _, t| { t.str(if p.lamp { p.say().no_light() } else { p.say().light_on() }); }, Msg::Lamp); });
                }).gap(8);
            }).gap(10); }).wide(Fill);
            small(u, |p, _, t| { t.str(match p.parts.camera.said() {
                carb::camera::Said::Nothing => p.say().camera_asks(), carb::camera::Said::Waits => p.say().camera_starts(), carb::camera::Said::Works => p.say().camera_works(),
                carb::camera::Said::No => p.say().not_allowed(), carb::camera::Said::Busy => p.say().camera_busy(), carb::camera::Said::Cannot => p.say().camera_none(),
            }); });
            u.when(|p, _| p.seen.is_some(), |u| { u.col(|u| {
                u.text(|p, _, t| { if let Some(c) = &p.seen { t.str(match c.kind { carb::code::Kind::Qr => "QR: ", carb::code::Kind::Ean => p.say().goods(), carb::code::Kind::Code128 => p.say().code() }).str(&c.text); } }).lines(8).wide(Fill);
                u.when(|p, _| p.seen.as_ref().is_some_and(|c| ["https://", "http://"].iter().any(|s| c.text.starts_with(s))), |u| { button(u, |p, _, t| { t.str(if p.parts.share.failed() { p.say().nothing_opens() } else { p.say().open_link() }); }, Msg::Link); });
            }).gap(10); }).wide(Fill);
            u.when(|p, _| !p.parts.camera.may(), |u| { button(u, say!(turn_on), Msg::Camera); });
            u.when(|p, _| p.shot.2.is_some(), |u| { u.col(|u| { u.picture(|p, _| p.shot.2.as_ref()).wide(Fill).radius(14); button(u, say!(save_photo), Msg::KeepShot); }).gap(10); }).wide(Fill);
        });
        card::<TORCH>(u, say!(torch), |u| {
            u.row(|u| {
                button(u, |p, _, t| { t.str(if p.parts.torch.is_on() == Some(true) { p.say().put_out() } else { p.say().kindle() }); }, Msg::Torch);
                u.text(|p, _, t| { t.str(match p.parts.torch.is_on() { None => p.say().none_here(), Some(true) => p.say().shines(), _ => p.say().is_dark() }); }).ink(Dim).wide(Fill).lines(2);
            }).gap(12);
        });
        card::<AWAKE>(u, say!(awake), |u| {
            small(u, |p, _, t| { t.str(if p.parts.awake.hold() { p.say().awake_say() } else { p.say().awake_none() }); });
        });
        card::<NFC>(u, say!(tags), |u| {
            small(u, |p, _, t| { t.str(match p.parts.nfc.said() {
                carb::nfc::Said::Nothing => p.say().tags_ask(), carb::nfc::Said::Waits => p.say().tags_wait(),
                carb::nfc::Said::No => p.say().not_allowed(), carb::nfc::Said::Cannot => p.say().tags_none(),
            }); });
            u.when(|p, _| p.tag.is_some(), |u| { u.text(|p, _, t| if let Some(tag) = &p.tag {
                t.str(match tag.kind {
                    Tagged::Sticker => p.say().tag_notes(), Tagged::Key => p.say().tag_key(), Tagged::Card => p.say().tag_card(),
                    Tagged::Felica => p.say().tag_felica(), Tagged::Far => p.say().tag_far(), Tagged::Unknown => p.say().tag_unknown(),
                }).str("\n");
                if !tag.id.is_empty() { p.say().tag_number(t, |t: &mut Out| for b in &tag.id { t.str(" "); for n in [*b >> 4, *b & 15] { t.str("0123456789ABCDEF".get(n as usize..n as usize + 1).unwrap_or("")); } }); t.str("\n"); }
                for n in &tag.says { t.str(match n { carb::nfc::Note::Text(s) | carb::nfc::Note::Address(s) => s }).str("\n"); }
                if tag.says.is_empty() { t.str(p.say().tag_says_nothing()); }
            }).wide(Fill).lines(12); }).wide(Fill);
            u.when(|p, _| p.parts.nfc.can(), |u| { u.row(|u| {
                u.when(|p, _| matches!(p.parts.nfc.said(), carb::nfc::Said::Nothing | carb::nfc::Said::No), |u| { button(u, say!(read_tags), Msg::Tags); });
                button(u, say!(write_tag), Msg::Over(Over::Write));
            }).gap(8); }).wide(Fill);
        });
        card::<ABOUT>(u, say!(device), |u| {
            fact(u, say!(model), |p, _, t| { let m = p.parts.about.machine(); known(p, t, &[m.maker, m.model]); });
            fact(u, say!(system), |p, _, t| { let m = p.parts.about.machine(); known(p, t, &[m.system, m.version]); });
            fact(u, say!(language), |p, _, t| known(p, t, &[&p.parts.about.language()]));
            // asked by a part of the app's own, `parts/zone`
            fact(u, say!(zone), |p, _, t| known(p, t, &[&p.zone]));
            fact(u, say!(inside), |p, _, t| { let m = p.parts.about.machine(); p.say().cores(t, m.cores, m.memory.div_ceil(1024)) });
            fact(u, say!(battery), |p, _, t| match p.parts.about.battery() { Some(b) if b.fed => p.say().battery_fed(t, b.percent as u32), Some(b) => p.say().battery_is(t, b.percent as u32), None => { t.str(p.say().unknown()); } });
            fact(u, say!(net), |p, _, t| { t.str(match p.parts.about.net() { Net::No => p.say().net_no(), Net::Yes => p.say().net_yes(), Net::Free => p.say().net_free(), Net::Counted => p.say().net_counted() }); });
            fact(u, say!(free), |p, _, t| match p.parts.about.free() { Some(n) => p.say().gigabytes(t, n / 1024), None => { t.str(p.say().unknown()); } });
        });
        card::<PLACE>(u, say!(place), |u| {
            u.when(|p, _| p.parts.place.at().is_some(), |u| { u.col(|u| {
                u.text(|p, _, t| if let Some(s) = p.parts.place.at() { degrees(s.lat, p.say().point(), t); t.str("°  "); degrees(s.lon, p.say().point(), t); t.str("°"); }).font(20, 26).bold().wide(Fill).lines(3);
                small(u, |p, _, t| if let Some(s) = p.parts.place.at() { p.say().place_near(t, s.near, metres((s.lat, s.lon), (488_583_700, 22_944_800)) / 1000) });
            }).gap(4); }).wide(Fill);
            small(u, |p, _, t| { t.str(match p.parts.place.said() {
                carb::place::Said::Nothing => p.say().place_asks(), carb::place::Said::Waits => p.say().place_seeks(), carb::place::Said::Here => p.say().place_here(),
                carb::place::Said::No => p.say().not_allowed(), carb::place::Said::Cannot => p.say().place_none(),
            }); });
            u.when(|p, _| matches!(p.parts.place.said(), carb::place::Said::Nothing | carb::place::Said::No), |u| { button(u, say!(where_am_i), Msg::Where); });
            u.when(|p, _| p.parts.place.at().is_some(), |u| { button(u, |p, _, t| { t.str(if p.parts.share.failed() { p.say().no_map() } else { p.say().on_the_map() }); }, Msg::Map); });
        });
        card::<SENSE>(u, say!(sensors), |u| {
            small(u, say!(sensors_say));
            sensor(u, say!(tilt), |p, _, t| felt(p, What::Pull, 1000, p.say().unit_tilt(), 3, t), |p, _| at(p, What::Pull, 10), level);
            sensor(u, say!(turning), |p, _, t| felt(p, What::Turn, 100, p.say().unit_turning(), 3, t), |p, _| at(p, What::Turn, 10), level);
            sensor(u, say!(compass), |p, _, t| felt(p, What::Heading, 100, "°", 1, t), |p, _| at(p, What::Heading, 10), compass);
            sensor(u, say!(brightness), |p, _, t| felt(p, What::Light, 1, p.say().unit_brightness(), 1, t), |p, _| at(p, What::Light, 1), lamp);
            sensor(u, say!(near), |p, _, t| match p.parts.sense.read(What::Near) { Read::Is([is, ..]) => { t.str(if is == 0 { p.say().near_no() } else { p.say().near_yes() }); } _ => felt(p, What::Near, 1, "", 1, t) }, |p, _| of(p, What::Near, 0, 1), much);
            sensor(u, say!(air), |p, _, t| felt(p, What::Air, 100, p.say().unit_air(), 1, t), |p, _| of(p, What::Air, 95_000, 10_000), much);
            sensor(u, say!(warmth), |p, _, t| felt(p, What::Warmth, 100, " °C", 1, t), |p, _| of(p, What::Warmth, -2000, 6000), much);
            sensor(u, say!(damp), |p, _, t| felt(p, What::Damp, 100, " %", 1, t), |p, _| of(p, What::Damp, 0, 10_000), much);
            small(u, |p, _, t| match p.parts.steps.said() {
                carb::steps::Said::Is(n) => p.say().steps_are(t, n),
                said => { t.str(match said { carb::steps::Said::Nothing => p.say().steps_ask(), carb::steps::Said::No => p.say().not_allowed(), carb::steps::Said::Cannot => p.say().steps_none(), _ => p.say().steps_wait() }); }
            });
            u.when(|p, _| matches!(p.parts.steps.said(), carb::steps::Said::Nothing | carb::steps::Said::No), |u| { button(u, say!(count_steps), Msg::Walk); });
        });
        card::<LOCK>(u, say!(fingerprint), |u| {
            u.row(|u| {
                button(u, say!(ask), Msg::Ask);
                u.text(|p, _, t| { t.str(match p.parts.lock.said() { Said::Nothing => p.say().lock_say(), Said::Waits => p.say().lock_waits(), Said::Yes => p.say().lock_yes(), Said::No => p.say().lock_no(), Said::Cannot => p.say().lock_none() }); }).ink(Dim).wide(Fill).lines(3);
            }).gap(12);
        });
        small(u, |p, _, t| p.say().year(t, date(p.today).0));
        u.stack(|u| { u.zoom(8, |u: &mut Build<Page, Inside, Msg>| { u.draw(0, 0, |p, _| (p.say(), p.today), year).full(); }).high(420); }).pad(10, 6, 10, 6).bg(Card).radius(18);
    }).pad(0, 16, 24, 16).gap(12).max_w(WIDE); }).align(Align::Center); });
    // all goes by under it
    u.col(|u| { bar(u, Text, |u| { u.row(|u| {
        // both are understood without a word: who opens it may not read what it speaks
        sign(u, Msg::Over(Over::Speak), |u| { u.draw(28, 21, |p, _| p.say(), |say, r, c| flag(say.flag(), r, c)); });
        sign(u, Msg::Theme, |u| { u.draw(24, 24, |p, _| p.is_dark(), |dark, r, c| c.icon(if dark { &SUN } else { &MOON }, r, Accent)); });
    }).gap(8).wide(Fit); }).pad(8, 16, 8, 16).max_w(WIDE); }).align(Align::Center).bg(Glass).blur(24);
    list::page(u);
    // small and over all others: only how long it has been there
    u.page(|p, _| p.parts.corner.is() == Some(true), Msg::Large, |u| {
        u.stack(|u| { u.text(|p, _, t| { carb::again(1000); let s = if p.since > 0 { p.now().saturating_sub(p.since) } else { 0 }; t.two(s / 60).str(":").two(s % 60); }).font(44, 52).bold(); }).full().align(carb::Align::Center);
    });
    u.sheet(|p, _| p.over == Some(Over::Speak), Msg::Shut, |u| choice(u, Page::say, |l| Msg::Speak(l.at() as u8))).pad(10, 10, 10, 10).max_w(320).bg(Card).radius(24);
    over(u, |p, _| p.over == Some(Over::Glass), say!(frosted), |u| {
        small(u, say!(glass_say));
        button(u, say!(remove), Msg::Shut);
    }).bg(Glass).blur(18);
    over(u, |p, _| p.over == Some(Over::Alarm), say!(alarm), |u| {
        u.row(|u| {
            steps(u, |p, _, t| { t.two(p.pick / 60); }, Msg::Shift(-60), Msg::Shift(60));
            u.text(|_, _, t| { t.str(":"); }).font(30, 40).bold();
            steps(u, |p, _, t| { t.two(p.pick % 60); }, Msg::Shift(-1), Msg::Shift(1));
        }).gap(6);
        small(u, |p, _, t| p.say().will_ring(t, |t: &mut Out| when(p.say(), p.picked(), minute(), t)));
        u.row(|u| { button(u, say!(in_two_minutes), Msg::From(2)); button(u, |p, _, t| { t.str(p.say().in_ten_minutes()); }, Msg::From(10)); button(u, say!(in_an_hour), Msg::From(60)); }).gap(8);
        u.row(|u| { main(u, say!(set_alarm), Msg::Alarm); button(u, say!(in_ten_seconds), Msg::Soon); }).gap(8);
        u.when(|p, _| p.parts.notices.wait_for_us(), |u| { small(u, say!(rings_while_open)); }).wide(Fill);
    });
    over(u, |p, _| p.over == Some(Over::Write), say!(write_title), |u| {
        u.when(|p, _| p.wish == Wish::No, |u| { u.col(|u| {
            note(u);
            small(u, say!(write_say));
            main(u, say!(write), Msg::Write);
        }).gap(12); }).wide(Fill);
        u.when(|p, _| p.wish != Wish::No, |u| { u.col(|u| {
            u.text(|p, _, t| { t.str(match (p.wish, p.parts.nfc.said()) {
                (Wish::Done, _) => p.say().written(), (_, carb::nfc::Said::No) => p.say().nfc_off(), (Wish::Refused, _) => p.say().tag_refused(), _ => p.say().hold_tag(),
            }); }).wide(Fill).lines(4);
            button(u, |p, _, t| { t.str(if p.wish == Wish::Done { p.say().done() } else { p.say().cancel() }); }, Msg::Shut);
        }).gap(12); }).wide(Fill);
    });
    over(u, |p, _| p.over == Some(Over::Link), say!(link), |u| {
        small(u, say!(link_came));
        u.text(|p, _, t| { t.str(&p.by_link); }).wide(Fill).lines(9);
        button(u, say!(done), Msg::Shut);
    });
    over(u, |p, _| p.over == Some(Over::Note), say!(note), |u| {
        paper(u.write(|p, _, t| { t.str(&p.draft); }, |p, t| p.draft = t)).enter(Msg::Keep).ready();
        u.row(|u| { main(u, say!(save), Msg::Keep); button(u, say!(cancel), Msg::Shut); }).gap(8);
    });
}).full(); }
/// So wide a page is at most, in the middle of a wide window.
const WIDE: i16 = 560;
/// The name of the page, and what is on the right of it.
fn bar(u: &mut Ui, ink: Role, right: impl FnOnce(&mut Ui)) -> Made<'_, Page, (), Msg, Many> { u.row(|u| { u.text(say!(polygon)).font(24, 32).bold().ink(ink).lines(2); u.space(); right(u) }) }
/// A picture to press.
fn sign(u: &mut Ui, m: Msg, inside: impl FnOnce(&mut Ui)) { u.stack(inside).size(Dp(44), Dp(44)).align(Align::Center).bg(Well).radius(22).tap(m); }
pub static MOON: Art = carb::art!(24, "M21 12.8A9 9 0 1 1 11.2 3A7 7 0 0 0 21 12.8Z");
pub static SUN: Art = carb::art!(24, "M12 7A5 5 0 1 1 12 17A5 5 0 1 1 12 7ZM13 4.7 13 1 11 1 11 4.7ZM17.9 7.55 20.5 4.93 19.1 3.51 16.5 6.13ZM19.3 13 23 13 23 11 19.3 11ZM16.5 17.9 19.1 20.5 20.5 19.1 17.9 16.5ZM11 19.3 11 23 13 23 13 19.3ZM6.13 16.5 3.51 19.1 4.93 20.5 7.55 17.9ZM4.7 11 1 11 1 13 4.7 13ZM7.55 6.13 4.93 3.51 3.51 4.93 6.13 7.55Z");
/// What goes to a printer.
fn sheet(u: &mut Ui) {
    u.col(|u| {
        u.text(say!(polygon)).font(28, 36).bold().wide(Fill);
        u.when(|p, _| !p.store.one(Is::note).is_empty(), |u| { u.text(|p, _, t| { t.str(p.store.one(Is::note)); }).wide(Fill); }).wide(Fill);
        u.when(|p, _| p.photo.is_some(), |u| { u.picture(|p, _| p.photo.as_ref()).radius(14).wide(Fill); }).wide(Fill);
        u.when(|p, _| p.photo.is_none(), |u| { u.draw(0, 220, |_, _| false, |_, r, c| view(r, c)).wide(Fill); }).wide(Fill);
        u.list(|_, _| 120, |_, _, i| i, |u| {
            u.row(|u| {
                u.draw(20, 20, |_, _| false, |_, r, c| ring(r, c));
                u.text(|p, i, t| { let (y, m, d) = date(p.today + i); t.two(d).str(".").two(m).str(".").num(y); }).wide(Fill);
            }).gap(12).pad(6, 0, 6, 0).align(Align::Center);
        });
    }).gap(12).full();
}
/// A window over the page.
pub(crate) fn over(u: &mut Ui, on: fn(&Page, ()) -> bool, title: Says, inside: impl FnOnce(&mut Ui)) -> Made<'_, Page, (), Msg, Many> {
    u.sheet(on, Msg::Shut, |u| { u.text(title).font(22, 28).bold().wide(Fill).lines(2); inside(u) }).pad(20, 20, 24, 20).gap(14).bg(Card).radius(24)
}
/// A number of two digits, and what makes it smaller and larger.
fn steps(u: &mut Ui, n: Says, less: Msg, more: Msg) {
    u.row(|u| { button(u, |_, _, t| { t.str("−"); }, less); u.text(n).font(30, 40).bold(); button(u, |_, _, t| { t.str("+"); }, more); }).wide(Fit).gap(8);
}
/// The minute `at`, for who reads it in the minute `now`.
fn when(say: Say, at: u32, now: u32, t: &mut Out) {
    let (left, of) = (at.saturating_sub(now), at % DAY);
    let time = |t: &mut Out| { t.two(of / 60).str(":").two(of % 60); };
    let left = |t: &mut Out| match (left / 60, left % 60) { (0, 0) => { t.str(say.right_now()); } (0, m) => say.in_minutes(t, m), (h, 0) => say.in_hours(t, h), (h, m) => say.in_hours_minutes(t, m, h) };
    match (at / DAY).saturating_sub(now / DAY) { 0 => say.today_at(t, time, left), 1 => say.tomorrow_at(t, time, left), _ => say.later_at(t, time, left) }
}
fn note(u: &mut Ui) -> Made<'_, Page, (), Msg, Pen> { paper(u.write(|p, _, t| { t.str(p.store.one(Is::note)); }, |p, t| p.store.set(Is::note, &t))) }
fn paper(m: Made<'_, Page, (), Msg, Pen>) -> Made<'_, Page, (), Msg, Pen> { m.hint(say!(note)).lines(6).pad(12, 14, 12, 14).bg(Well).radius(12) }
/// A bar that is full so far, of 1024.
fn filled(v: i32, r: Rect, c: &mut Canvas) { c.round(r, 12, 0, Well); if v > 0 { c.round(Rect { w: (r.w * v / 1024).max(r.h), ..r }, 12, 0, Accent) } }
/// Its head opens it and closes it. What is closed is not there: its sensors sleep and its clocks stand.
fn card<const N: u32>(u: &mut Ui, title: Says, inside: impl FnOnce(&mut Ui)) {
    const { assert!(N < CARDS) }
    let open: fn(&Page, ()) -> bool = |p, _| p.open >> N & 1 != 0;
    u.col(|u| { head(u, title, open, Msg::Open(N as u8)); u.unfold(open, |u| { u.col(inside).pad(2, 16, 16, 16).gap(10); }).wide(Fill); }).bg(Card).radius(18);
}
fn head(u: &mut Ui, title: Says, open: fn(&Page, ()) -> bool, turns: Msg) {
    u.row(|u| { u.text(title).font(18, 24).bold().wide(Fill).lines(3); u.draw(20, 20, open, |on, r, c| c.icon(if on { &UP } else { &DOWN }, r, Dim)); }).min_h(52).pad(6, 16, 6, 16).gap(12).radius(18).tap(turns);
}
pub static DOWN: Art = carb::art!(20, "M3 7 5 5 10 10 15 5 17 7 10 14Z");
pub static UP: Art = carb::art!(20, "M3 13 10 6 17 13 15 15 10 10 5 15Z");
fn fact(u: &mut Ui, name: Says, says: Says) { u.row(|u| { u.text(name).font(14, 20).ink(Dim).lines(2); u.space(); u.text(says).font(15, 20).lines(2); }).wide(Fill).gap(12); }
/// Minutes and seconds of so many milliseconds.
fn time(t: &mut Out, ms: u32) { t.num(ms / 60_000).str(":").two(ms / 1000 % 60); }
fn known(p: &Page, t: &mut Out, words: &[&str]) {
    let mut any = false;
    for w in words { if !w.is_empty() { t.str(if any { " " } else { "" }).str(w); any = true } }
    if !any { t.str(p.say().unknown()); }
}
/// Ten-millionths of a degree, to a metre.
fn degrees(v: i32, point: &str, t: &mut Out) {
    let (whole, mut part) = (v.unsigned_abs() / 10_000_000, v.unsigned_abs() % 10_000_000 / 100);
    t.str(if v < 0 { "-" } else { "" }).num(whole).str(point);
    for _ in 0..5 { t.num(part / 10_000 % 10); part = part % 10_000 * 10 }
}
pub(crate) fn small(u: &mut Ui, says: Says) { u.text(says).font(14, 20).ink(Dim).wide(Fill).lines(9); }
fn count(u: &mut Ui, n: Says, what: Says) { u.col(|u| { u.text(n).font(26, 32).bold().ink(Accent); u.text(what).font(13, 18).ink(Dim).lines(3); }).wide(Fit); }

/// On the home screen: the note, which opens the window to be written in, a number that is changed there, a clock, and what moves
/// under a finger: the cards, the picture of the last notice that had one, and ten times as many rows as that number says, each
/// with ten things to press: a home screen takes only a part of that, and has to say so.
fn widget(u: &mut Ui) {
    u.col(|u| {
        u.row(|u| { u.text(|p, _, t| { let s = p.store.one(Is::note); t.str(if s.is_empty() { p.say().note_here() } else { s }); }).font(15, 20).wide(Fill).lines(2); }).wide(Fill).min_h(44).pad(6, 14, 6, 14).bg(Well).radius(12).tap(Msg::Over(Over::Note));
        // the buttons stay under the finger, however long the number becomes
        u.row(|u| { u.text(|p, _, t| { t.num(p.store.one(Is::times)); }).font(30, 40).bold().wide(Fill); button(u, |_, _, t| { t.str("−"); }, Msg::Less); button(u, |_, _, t| { t.str("+"); }, Msg::Count); }).wide(Fill).gap(8);
        u.when(|p, _| p.store.one(Is::until) != 0, |u| { clock(u, 0, 34, |p, _| if p.store.one(Is::down) { Clock::To(p.store.one(Is::until)) } else { Clock::From(p.store.one(Is::until)) }, Accent).wide(Fill); }).wide(Fill);
        u.list(|p, _| p.cards().len() as u32 + p.is_drawn() as u32 + p.store.one(Is::times).saturating_mul(10), |_, _, i| i, |u| { u.col(|u| {
            u.when(|p, i| p.line(i) == Line::Card, line).wide(Fill);
            u.when(|p, i| p.line(i) == Line::View, |u| { u.draw(0, 120, |_, _| false, |_, r, c| view(r, c)).wide(Fill); }).wide(Fill);
            u.when(|p, i| p.line(i) == Line::Ten, |u| { u.row(|u| { u.text(|_, i, t| { t.num(i); }).font(12, 16).ink(Dim).pad(0, 0, 0, 10); ten::<0>(u); ten::<1>(u); ten::<2>(u); ten::<3>(u); ten::<4>(u); ten::<5>(u); ten::<6>(u); ten::<7>(u); ten::<8>(u); ten::<9>(u); }).wide(Fill).bg(Well).radius(12).tap(Msg::Count); }).wide(Fill);
        }).pad(0, 0, 6, 0); });
    }).full().pad(12, 14, 12, 14).gap(8);
}
type Row = Build<Page, u32, Msg>;
#[derive(PartialEq)]
enum Line { Card, View, Ten }
/// The card at this place; a tap puts it first.
fn line(u: &mut Row) {
    u.row(|u| {
        u.draw(14, 14, |p, i| p.card(i as usize) as u32, |c, r, to| to.round(r, r.w, 0, paint(c)));
        u.text(|p, i, t| p.say().card(t, p.card(i as usize) as u32 + 1)).wide(Fill);
    }).wide(Fill).min_h(44).pad(0, 14, 0, 14).gap(12).bg(Well).radius(12).tap_with(|i| Msg::Up(i as u8));
}
/// A tap says how many.
fn ten<const N: u32>(u: &mut Row) { u.row(|u| { u.space(); u.text(|_, _, t| { t.num(N); }).font(14, 20); u.space(); }).wide(Fill).high(44).tap(Msg::Times(N)); }
fn paint(c: u32) -> Role { match c % 4 { 0 => Red, 1 => Green, 2 => Blue, _ => Gold } }

// ---- drawn by hand --------------------------------------------------------------------------------------------------------
/// Hills under a sun.
fn view(r: Rect, c: &mut Canvas) {
    static FAR: Art = carb::art!(100, "M0 84 22 70 40 79 66 64 100 82 100 100 0 100Z");
    static NEAR: Art = carb::art!(100, "M0 92 30 82 58 92 82 85 100 90 100 100 0 100Z");
    c.within(r, |c| {
        c.round(r, 0, 0, Mark);
        let d = r.h / 3;
        c.round(Rect::new(r.x + r.w * 2 / 3, r.y + r.h / 8, d, d), d, 0, Gold);
        let all = Rect::new(r.x, r.bottom() - r.w, r.w, r.w);
        c.icon(&FAR, all, Blue);
        c.icon(&NEAR, all, Green);
    });
}
/// What lies over the living picture: where the face goes, or the corners of a square to look through.
fn aim(face: bool, r: Rect, c: &mut Canvas) {
    static FACE: Art = carb::art!(1000, "M69 1000 73 961 82 928 97 902 115 880 138 862 164 847 195 834 228 823 264 813 300 802 330 791 355 778 374 762 388 743 396 719 399 690 396 657 387 629 372 602 355 579 339 555 326 529 315 502 305 472 299 441 294 407 293 372 296 331 303 293 315 259 332 228 352 202 375 180 402 162 432 150 465 142 500 139 535 142 568 150 598 162 625 180 648 202 668 228 685 259 697 293 704 331 707 372 706 407 701 441 695 472 685 502 674 529 661 555 645 579 628 602 613 629 604 657 601 690 604 719 612 743 626 762 645 778 670 791 700 802 736 813 772 823 805 834 836 847 862 862 885 880 903 902 918 928 927 961 931 1000 945 999 941 958 931 923 915 894 895 870 870 850 842 834 810 821 776 810 740 799 705 789 676 778 653 766 636 753 624 736 617 716 615 690 618 660 626 634 640 610 657 587 673 562 687 535 699 506 708 476 715 443 720 408 721 372 718 329 710 289 698 253 680 221 659 193 633 169 604 150 572 136 537 128 500 125 463 128 428 136 396 150 367 169 341 193 320 221 302 253 290 289 282 329 279 372 280 408 285 443 292 476 301 506 313 535 327 562 343 587 360 610 374 634 382 660 385 690 383 716 376 736 364 753 347 766 324 778 295 789 260 799 224 810 190 821 158 834 130 850 105 870 85 894 69 923 59 958 55 999Z");
    let d = r.w.min(r.h);
    if face { return c.icon(&FACE, Rect::new(r.x + (r.w - d) / 2, r.bottom() - d, d, d), OnAccent) }
    let (s, l) = (d * 3 / 5, d / 10);
    let all = Rect::new(r.x + (r.w - s) / 2, r.y + (r.h - s) / 2, s, s);
    for (x, y) in [(all.x, all.y), (all.right() - l, all.y), (all.x, all.bottom() - l), (all.right() - l, all.bottom() - l)] { c.within(Rect::new(x, y, l, l), |c| c.round(all, s / 12, (s / 60).max(2), OnAccent)) }
}
fn sensor(u: &mut Ui, name: Says, says: Says, at: fn(&Page, ()) -> (u32, u32), paint: fn((u32, u32), Rect, &mut Canvas)) {
    u.row(|u| { u.draw(56, 56, at, paint); u.col(|u| { u.text(name).font(14, 20).ink(Dim).wide(Fill).lines(3); u.text(says).bold().wide(Fill).lines(3); }); }).gap(14);
}
/// So many of its three numbers, in units of `one`.
fn felt(p: &Page, w: What, one: i32, unit: &str, n: usize, t: &mut Out) {
    match p.parts.sense.read(w) {
        Read::Absent => { t.str(p.say().none_here()); }
        Read::Waits => { t.str("…"); }
        Read::Is(v) => {
            for (i, v) in v.iter().take(n).enumerate() {
                let v = if one == 1 { *v } else { (v + v.signum() * one / 20).checked_div(one / 10).unwrap_or(0) };
                // a full turn is none
                let v = if matches!(w, What::Heading) { v % 3600 } else { v };
                t.str(if i > 0 { "  " } else { "" }).str(if v < 0 { "-" } else { "" });
                let v = v.unsigned_abs();
                if one == 1 { t.num(v); } else { t.num(v / 10).str(p.say().point()).num(v % 10); }
            }
            t.str(unit);
        }
    }
}
/// Two of its numbers, as fine as a picture shows them: what trembles unseen is not painted.
fn at(p: &Page, w: What, one: i32) -> (u32, u32) { if let Read::Is([x, y, _]) = p.parts.sense.read(w) { (x.checked_div(one).unwrap_or(0) as u32, y.checked_div(one).unwrap_or(0) as u32) } else { (0, 0) } }
/// How far its number is from the least to `most` more, in thousandths.
fn of(p: &Page, w: What, least: i32, most: i32) -> (u32, u32) { if let Read::Is([x, ..]) = p.parts.sense.read(w) { (((x - least).max(0).min(most) as i64 * 1000).checked_div(most as i64).unwrap_or(0) as u32, 0) } else { (0, 0) } }
/// The ball fills the ring.
fn much((n, _): (u32, u32), r: Rect, c: &mut Canvas) { let d = r.w * (200 + n as i32 * 4 / 5) / 1000; ring(r, c); c.round(Rect::new(r.x + (r.w - d) / 2, r.y + (r.h - d) / 2, d, d), d, 0, Accent) }
fn ring(r: Rect, c: &mut Canvas) { c.round(r, r.w, (r.w / 28).max(1), Dim) }
/// A dot so many thousandths of the ring from its middle.
fn dot(r: Rect, x: i32, y: i32, c: &mut Canvas) {
    let (d, way) = (r.w / 4, r.w * 3 / 8);
    c.round(Rect::new(r.x + way + x.clamp(-1000, 1000) * way / 1000, r.y + way + y.clamp(-1000, 1000) * way / 1000, d, d), d, 0, Accent);
}
/// Four balls on their ways round: something bright for the glass to lie on.
fn balls(now: i32, r: Rect, c: &mut Canvas) {
    let (d, mut at) = (r.h * 2 / 5, now * 36_000 / 1024);
    c.round(r, r.h / 8, 0, Well);
    for of in [Red, Gold, Green, Blue] {
        c.round(Rect::new(r.x + (r.w - d) * (1000 + sine(at)) / 2000, r.y + (r.h - d) * (1000 + sine(2 * at + 9000)) / 2000, d, d), d, 0, of);
        at += 9000;
    }
}
/// A bubble goes to the side that is up.
fn level((x, y): (u32, u32), r: Rect, c: &mut Canvas) { ring(r, c); dot(r, x as i32, -(y as i32), c) }
/// The sticks, what lies on the shoulders over them, and the cross and the four buttons between.
fn gamepad(h: Held, r: Rect, c: &mut Canvas) {
    let (d, small) = (r.h * 3 / 5, r.h / 8);
    let mut key = |b: Button, x: i32, y: i32, w: i32, h_: i32| c.round(Rect::new(r.x + x, r.y + y, w, h_), small, if h.is(b) { 0 } else { (small / 8).max(1) }, if h.is(b) { Accent } else { Dim });
    let right = r.w - d;
    for (x, over, under, stick) in [(0, Button::LeftShoulder, Button::LeftTrigger, Button::LeftStick), (right, Button::RightShoulder, Button::RightTrigger, Button::RightStick)] {
        key(under, x, 0, d, small);
        key(over, x, small * 3 / 2, d, small);
        key(stick, x + (d - small) / 2, r.h - d + (d - small) / 2, small, small)
    }
    let (mid, low, step) = (r.w / 2, r.h - d / 2 - small / 2, small * 5 / 4);
    for (at, all) in [(mid - step * 2, [Button::Left, Button::Right, Button::Up, Button::Down]), (mid + step * 2, [Button::West, Button::East, Button::North, Button::South])] {
        for (b, (x, y)) in all.into_iter().zip([(-1, 0), (1, 0), (0, -1), (0, 1)]) { key(b, at - small / 2 + x * step, low + y * step, small, small) }
    }
    for (b, x) in [(Button::Select, -1), (Button::Home, 0), (Button::Start, 1)] { key(b, mid - small / 2 + x * step, small, small, small) }
    for (x, [a, b]) in [0, right].into_iter().zip(h.sticks) { let at = Rect::new(r.x + x, r.y + r.h - d, d, d); ring(at, c); dot(at, a as i32 * 10, b as i32 * 10, c) }
}
/// The dot is in the north.
fn compass((way, _): (u32, u32), r: Rect, c: &mut Canvas) { ring(r, c); let to = 36_000 - way as i32 * 10; dot(r, sine(to), -sine(to + 9000), c) }
/// In thousandths, of hundredths of a degree: a parabola of parabolas, never three thousandths off.
fn sine(a: i32) -> i32 { let (x, up) = (a.rem_euclid(18_000) as i64, if a.rem_euclid(36_000) < 18_000 { 1 } else { -1 }); let p = x * (18_000 - x); up * (4000 * p).checked_div(405_000_000 - p).unwrap_or(0) as i32 }
fn lamp((lux, _): (u32, u32), r: Rect, c: &mut Canvas) { let d = r.w * (4 + (32 - lux.leading_zeros() as i32).min(16)) / 20; ring(r, c); c.round(Rect::new(r.x + (r.w - d) / 2, r.y + (r.h - d) / 2, d, d), d, 0, Gold) }

impl Acts for Page { fn word(&self, a: Act) -> &'static str { let say = self.say(); match a { Act::Cut => say.cut(), Act::Copy => say.copy(), Act::Paste => say.paste(), Act::All => say.select_all(), Act::Undo => say.undo(), Act::Redo => say.redo() } } }
impl App for Page {
    type Msg = Msg;
    fn look() -> &'static Look { &crate::look::LOOK }
    fn screen(u: &mut Ui) { screen(u) }
    fn update(&mut self, m: Msg) { self.on(m) }
    fn dark(&mut self, system: bool) -> bool { self.listen(); self.system_dark = system; self.is_dark() }
    fn today(&mut self, day: u32) { self.today = day }
    fn news(&mut self) {
        while let Some(f) = self.parts.files.take() { self.came(f) }
        self.drawn();
        self.held();
        self.parts.print.pages(self, sheet);
        self.parts.player.news();
        while let Some((_, what)) = self.parts.secret.take() { self.told.clear(); self.told.add(core::str::from_utf8(&what).unwrap_or("")) }
        while let Some(one) = self.parts.people.take() { self.person = Some(one) }
        if let Some(z) = self.parts.zone.take() { self.zone = z }
        match self.parts.shortcuts.take() { Some(1) => self.on(Msg::Over(Over::Note)), Some(2) => self.on(Msg::Over(Over::Alarm)), _ => {} }
        match self.parts.tray.take() { Some(1) => self.on(Msg::Over(Over::Note)), Some(2) => self.on(Msg::Count), _ => {} }
        if self.parts.tile.take() { self.on(if self.store.one(Is::tile) { Msg::Over(Over::Note) } else if self.runs() { Msg::Stop } else { Msg::Watch }) }
        while let Some(s) = self.parts.links.take() { self.by_link = s; self.on(Msg::Over(Over::Link)) }
        self.listen();
        if let Some(id) = self.parts.notices.opened() { self.opened = Some(id); if id == ALARM { self.store.set(Is::rings, 0) } }
        self.parts.widget.paint(self, widget, |m| matches!(m, Msg::Over(_)))
    }
}
impl Keeps for Page { type Kept = Kept; fn store(&mut self) -> &mut Store { &mut self.store } }
/// Something to look at, for the checks.
pub fn fill(s: &mut Store) { s.set(Is::note, "Купить молоко и позвонить маме"); s.set(Is::times, 7); s.set(Is::until, 4_000_000_000); s.set(Is::down, true); list::fill(s, 60) }
#[test]
fn the_sine_is_one() { for a in 0..36_000 { let is = (a as f64 / 18_000.0 * core::f64::consts::PI).sin() * 1000.0; assert!((sine(a) as f64 - is).abs() < 3.0, "{a}: {} {is}", sine(a)) } }
