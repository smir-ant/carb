//! What an event means and when to draw. One window, one thread.
#![forbid(unsafe_code)]
use crate::{disk, sys::{Surface, now as clock}};
use alloc::{boxed::Box, string::String};
use carb::{Clip, Env, Hold, Key, Live, Past, Touch};

/// What Java must do after a call.
pub mod say {
    pub const FRAME: i32 = 1;
    pub const DARK: i32 = 2;
    pub const BACK: i32 = 4;
    /** something is written; `LINES`: and Enter makes a line of it */ pub const TEXT: i32 = 8;
    /** the keyboard must begin anew: another field, or a text it knows nothing of */ pub const RETYPE: i32 = 16;
    pub const KEYS: i32 = 32;
    pub const SAVE: i32 = 64;
    pub const LINES: i32 = 128;
    /** the keyboard must hear where the cursor is, or what a key has done */ pub const MOVE: i32 = 256;
    pub const COPY: i32 = 512;
    pub const PASTE: i32 = 1024;
    pub const KNOCK: i32 = 2048;
    /** the mouse is over a text */ pub const OVER: i32 = 4096;
    /** the window lies over another app, and nothing is left in it */ pub const GONE: i32 = 8192;
    /** the app wants to look again, though nothing happens: `at(4)` says in how many milliseconds */ pub const WAKE: i32 = 16384;
}
/// A key as Android numbers them, the character it stands for (0: none) and the keys held with it.
fn key(code: i32, c: i32, meta: i32) -> Option<(Key, Hold)> {
    let h = Hold { shift: meta & 1 != 0, ctrl: meta & 0x11000 != 0 };
    let command = |c| Some((carb::letter(c)?, Hold { shift: false, ctrl: true }));
    Some((match code {
        67 => Key::Erase, 112 => Key::Delete, 66 | 160 => Key::Enter, 4 | 111 => Key::Back, 19 => Key::Up, 20 => Key::Down, 21 => Key::Left, 22 => Key::Right,
        122 => Key::Home, 123 => Key::End, 92 => Key::PageUp, 93 => Key::PageDown,
        277 => return command('x'), 278 => return command('c'), 279 => return command('v'),
        // a letter with `Ctrl` is named by its place, so a Russian layout has them too; with `Alt` it writes
        29..=54 if h.ctrl && meta & 2 == 0 => carb::letter((b'a' + (code - 29) as u8) as char)?,
        _ => return char::from_u32(c as u32).filter(|c| !c.is_control()).and_then(carb::letter).map(|k| (k, Hold { ctrl: h.ctrl && meta & 2 == 0, ..h })),
    }, h))
}
pub struct Shell {
    live: Box<dyn Live>, env: Env, surface: Option<Surface>,
    /** the keyboard's own copy: which field, its text, and where it stands as `Writes` has it */ field: u32, typed: String, at: [usize; 4], /** the next look, in milliseconds; and Java knows of it */ wake: (u32, bool),
    /** a key has changed the text: the keyboard need not begin anew */ keyed: bool, /** for the clipboard */ copied: String,
    /** something happened since the last frame */ dirty: bool, /** the surface has nothing of ours yet */ whole: bool, /** of its pictures */ past: Past, /** a refresh is asked for */ armed: bool, /** when the last picture was begun */ drawn: u32,
}
impl Shell {
    pub fn new(live: Box<dyn Live>) -> Shell { Shell { live, env: Env::EMPTY, surface: None, field: 0, typed: String::new(), at: [0; 4], wake: (u32::MAX, true), keyed: false, copied: String::new(), dirty: true, whole: true, past: Past::default(), armed: false, drawn: 0 } }
    pub fn window(&mut self, s: Option<Surface>, w: i32, h: i32) {
        self.surface = s;
        (self.whole, self.dirty) = (true, true);
        if self.surface.is_some() { (self.env.w, self.env.h) = (w, h); self.live.resize(self.env) }
    }
    pub fn env(&mut self, dp: i32, sp: i32, how: i32) {
        let unit = |v: i32| v.max(64).min(4096) as u16;
        self.env = Env { dp: unit(dp), sp: unit(sp), dark: how & 1 != 0, still: how & 2 != 0, bare: how & 4 != 0, ..self.env };
        self.place();
    }
    pub fn safe(&mut self, safe: [i32; 4], solid: bool) { (self.env.safe, self.env.solid) = (safe, solid); self.place() }
    fn place(&mut self) { if self.env.w > 0 { self.live.resize(self.env) } self.dirty = true }
    /// `kind`: 0 down, 1 up, 2 move, 3 taken away; of a mouse 4 down, 5 down with `Shift`, 6 its other button; `ms`: when
    /// the glass felt it.
    pub fn touch(&mut self, kind: i32, id: i32, x: i32, y: i32, ms: u32) {
        let t = match kind { 0 => Touch::Down, 1 => Touch::Up, 2 => Touch::Move, 4 | 5 => Touch::Press(kind == 5), 6 => Touch::Menu, _ => Touch::Cancel };
        self.live.touch(t, id, x, y, ms);
        self.dirty = true;
    }
    pub fn mouse(&mut self, at: Option<(i32, i32)>) { self.live.mouse(at); self.dirty = true }
    pub fn wheel(&mut self, x: i32, y: i32, by: (i32, i32), zooms: bool) { self.live.wheel(x, y, by, zooms); self.dirty = true }
    /// `false`: not for us.
    pub fn key(&mut self, code: i32, c: i32, meta: i32) -> bool {
        let Some((k, h)) = key(code, c, meta) else { return false };
        self.dirty = true;
        let used = self.live.key(k, h);
        self.keyed = used && !matches!(k, Key::Enter | Key::Back);
        used
    }
    /// The keyboard has this now; -1: nothing is composed.
    pub fn write(&mut self, text: String, at: [i32; 4]) {
        self.at = at.map(|v| v.max(0) as usize);
        self.live.told(&text, self.at);
        self.typed = text;
        self.dirty = true;
    }
    carb::writes! {
    /// What the keyboard must hold now, and where it then stands.
    pub fn text(&mut self) -> &str {
        use carb::Grow as _;
        self.typed.clear();
        if let Some(w) = self.live.writes() { self.typed.add(w.text); (self.field, self.at) = (w.field, w.at) }
        &self.typed
    }
    pub fn copied(&self) -> &str { &self.copied }
    }
    pub fn at(&self, i: i32) -> i32 { self.at.get(i as usize).map_or(self.wake.0 as i32, |v| *v as i32) }
    pub fn news(&mut self) { self.live.news(); self.dirty = true }
    pub fn paste(&mut self, t: &str) { self.live.paste(t); self.dirty = true }
    /// After an event: at rest it is answered at once, not at the next refresh. While frames run, the refresh takes it:
    /// one picture per refresh, or pictures would queue up and every answer would be late.
    pub fn done(&mut self) -> i32 {
        // the screen may have to say that something could not be written, or that it could at last
        if let Some(ok) = disk::SLOT.ended() { self.live.saved(ok); self.dirty = true }
        if self.dirty && !self.armed { self.draw(clock()) }
        self.wants()
    }
    /// The system shows the window only after this one: it must be whole and now.
    pub fn redraw(&mut self) -> i32 { self.whole = true; self.draw(clock()); self.wants() }
    pub fn frame(&mut self, at: u32) -> i32 {
        // Fingers come before the frame of the same refresh, and one of them may have been answered with a picture already.
        if self.drawn.wrapping_sub(at) < 1 << 31 { self.armed = true; return self.wants() }
        let again = core::mem::take(&mut self.armed);
        if again || self.dirty { self.draw(at) }
        self.wants()
    }
    /// A new surface waits for the refresh: `redraw` usually comes first.
    pub fn later(&mut self) -> i32 { self.armed = true; self.wants() }
    fn wants(&mut self) -> i32 {
        let calls = self.live.calls();
        let job = if disk::SLOT.free() { self.live.job() } else { None };
        let saves = job.is_some_and(|j| disk::SLOT.offer(j));
        let clip = match self.live.clip() { Some(Clip::Take(t)) => { self.copied = t; say::COPY } Some(Clip::Give) => say::PASTE, None => 0 };
        let flag = |on: bool, f: i32| if on { f } else { 0 };
        let keyed = core::mem::take(&mut self.keyed);
        let wakes = !core::mem::replace(&mut self.wake.1, true) && self.wake.0 < 1 << 31;
        let text = match self.live.writes() {
            Some(w) => {
                let anew = w.field != self.field || w.text != self.typed && !keyed;
                say::TEXT | flag(!w.sends, say::LINES) | if anew { say::RETYPE } else { flag(w.text != self.typed || w.at != self.at, say::MOVE) }
            }
            None => 0,
        };
        text | clip | flag(self.armed && self.surface.is_some(), say::FRAME) | flag(calls, say::KEYS) | flag(self.live.knocks(), say::KNOCK) | flag(saves, say::SAVE)
            | flag(self.live.holds_back(), say::BACK) | flag(self.live.is_dark() || self.env.is_bare(), say::DARK) | flag(self.live.gone(), say::GONE) | flag(carb::WRITES && self.live.over() == 1, say::OVER) | flag(wakes, say::WAKE)
    }
    fn draw(&mut self, now: u32) {
        self.armed = false;
        let Some(s) = &self.surface else { return };
        (self.dirty, self.drawn) = (false, clock());
        let p = self.live.frame(now);
        self.wake = (p.wake, false);
        let part = if self.whole { p.screen.window() } else { p.changed };
        let shown = !part.is_empty() && s.show(p.screen, part, &mut self.past);
        if shown { self.whole = false } else if !part.is_empty() { self.whole = true }
        self.armed = shown || p.again;
    }
}
