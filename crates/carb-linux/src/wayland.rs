//! A window by the words of Wayland, said by hand over its socket. The desktop hands out no frame and no shadow, so both are
//! painted here, around the picture of the app.
use crate::{GIVES, Host, MOST, Said, keys::Keys, rim::Rim, sys::{self, Fd, Shared}, wire::{self, Arg::{self, *}, In, Out}};
use alloc::{string::String, vec::Vec};
use carb::{Grow, Rect, Screen, Touch, Writes};
use carb_desk::{Button, Event, MOUSE, STEP};

/// What stands behind a number the two sides have agreed upon.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Is { Nothing, Tablets, Pens, /** a keyboard that is no more: what still comes for it brings a file along */ Gone, Display, Registry, Sync, Pool, Buffer, Frame, Region, Source, Compositor, Shm, Base, Surface, Shell, Top, Seat, Mouse, Keyboard, Fingers, Data, Clipboard, Scales, Scale, Views, View, Shapes, Shape, Activation, Token, Texts, Text, Pinches, Pinch, Idles, #[cfg(feature = "parts")] Idle }
/// The things of the desktop we use: the name, the newest version we know, what it is to us.
const WANTED: [(&str, u32, Is); 14] = [("wl_compositor", 4, Is::Compositor), ("wl_shm", 1, Is::Shm), ("xdg_wm_base", 4, Is::Base), ("wl_seat", 8, Is::Seat), (if GIVES { "wl_data_device_manager" } else { "" }, 3, Is::Data),
    ("wp_fractional_scale_manager_v1", 1, Is::Scales), ("wp_viewporter", 1, Is::Views), ("wp_cursor_shape_manager_v1", 1, Is::Shapes), ("xdg_activation_v1", 1, Is::Activation), (if carb::WRITES { "zwp_text_input_manager_v3" } else { "" }, 1, Is::Texts),
    ("zwp_pointer_gestures_v1", 1, Is::Pinches), ("wl_output", 2, Is::Nothing), ("zwp_tablet_manager_v2", 1, Is::Tablets), (if cfg!(feature = "parts") { "zwp_idle_inhibit_manager_v1" } else { "" }, 1, Is::Idles)];
const TEXTS: [&str; 4] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain", "STRING"];
/// How far around the window a mouse still takes hold of its edge.
const HOLD: i32 = 10;

struct Buffer { id: u32, busy: bool, /** what has changed since it was painted, in the window */ old: Rect }
struct Pool { mem: Shared, buffers: [Buffer; 2], w: i32, h: i32 }
#[derive(Default)] struct Offer { id: u32, text: Option<&'static str>, files: bool, /** 1: copied, 2: moved, as the two programs have agreed */ way: u32 }
/// What an input method has said since its last `done`.
#[derive(Default)] struct Ime { /** another field is asked about by another number */ on: bool, mark: Option<(String, [i32; 2])>, put: Option<String>, cut: [u32; 2], /** what it was told last */ told: Option<(String, [usize; 2], Rect)> }
pub struct Wayland {
    sock: Fd, out: Out, got: Vec<u8>, with: Vec<Fd>, is: Vec<Is>, free: Vec<u32>, /** the numbers of `WANTED` */ has: [u32; WANTED.len()],
    known: bool,
    surface: u32, shell: u32, top: u32, view: u32, shape: u32, clipboard: u32, text: u32,
    /** the window in units of the desktop */ size: (i32, i32), /** and as it was when it last stood free */ loose: (i32, i32), next: Option<(i32, i32)>, /** as large as the screen or at its side; as large as the screen */ stuck: bool, most: bool,
    /** 1/120 */ scale: i32, rim: Rim, shown: (i32, i32, i32, bool), pool: Option<Pool>, last: Option<Pool>, /** the desktop has not shown the last picture yet */ waits: bool,
    keys: Keys, /** the last word of the mouse or a key, and of the mouse coming in */ serial: u32, came: u32, at: (i32, i32), over: Over, pressed: u32,
    /** the first wait and those after it */ repeats: (u32, u32), held: Option<(u32, u32)>, wheel: [i32; 2], notches: [i32; 2], ctrl_zoom: i32,
    offers: Vec<Offer>, offer: Option<u32>, /** what is dragged over the window, and the word it came with */ drag: Option<(u32, u32)>, mine: Option<(u32, String)>, /** what is being sent to us, and whose number it has if it was dropped */ reads: Option<(Fd, Vec<u8>, Option<u32>)>, /** a finger that went down on the strip */ strip: Option<i32>, fingers: Vec<(i32, i32, i32)>, ime: Ime,
    /** each end of each pen: its number, that of its arrow, and whether it takes away */ pens: Vec<(u32, u32, bool)>, pen: Nib,
}
/// What a pen has said since its last `frame`; and the arrow of the mouse, as long as that is the pen's.
#[derive(Default)] struct Nib { at: [u32; 2], down: bool, was: bool, near: bool, press: u32, serial: u32, button: bool, arrow: (u32, u32) }
/// The number of a pen among the fingers, as the desktop would count them.
const PEN: u32 = 1 << 20;
/// Over what the mouse is.
#[derive(Clone, Copy, PartialEq, Eq, Default)] enum Over { #[default] Out, App, Strip, Edge(u32) }
/// A number with 8 bits behind the point.
fn fixed(v: i32, scale: i32) -> i32 { (v as i64 * scale as i64 / (256 * 120)) as i32 }

impl Wayland {
    /// Nothing is said yet.
    fn with(sock: Fd) -> Wayland {
        let is = carb::gather([Is::Nothing, Is::Display].into_iter());
        Wayland { sock, out: Out::default(), got: Vec::new(), with: Vec::new(), is, free: Vec::new(), has: [0; WANTED.len()], known: false, surface: 0, shell: 0, top: 0, view: 0, shape: 0, clipboard: 0, text: 0,
            size: (400, 720), loose: (400, 720), next: None, stuck: false, most: false, scale: 120, rim: Rim::default(), shown: Default::default(), pool: None, last: None, waits: true, keys: Keys::default(), serial: 0, came: 0, at: (0, 0), over: Over::Out, pressed: 0,
            repeats: (0, 0), held: None, wheel: [0; 2], notches: [0; 2], ctrl_zoom: 0, offers: Vec::new(), offer: None, drag: None, mine: None, reads: None, strip: None, fingers: Vec::new(), ime: Ime::default(), pens: Vec::new(), pen: Nib::default() }
    }
    pub fn open(title: &str, id: &str, said: &mut Vec<Said>) -> Option<Wayland> {
        let sock = Fd::left(c"WAYLAND_SOCKET").or_else(|| {
            let name = sys::env(c"WAYLAND_DISPLAY").map_or(b"wayland-0".as_slice(), |n| n.to_bytes());
            let mut p = Vec::new();
            if !name.starts_with(b"/") { p.add(sys::env(c"XDG_RUNTIME_DIR")?.to_bytes()); p.add(b'/'); }
            p.add(name);
            Fd::dial(&p)
        })?;
        let mut w = Wayland::with(sock);
        let registry = w.new(Is::Registry);
        w.out.ask(1, 1, [U(registry)]);
        let sync = w.new(Is::Sync);
        w.out.ask(1, 0, [U(sync)]);
        while !w.known { if !w.step(said) { return None } }
        let [surface, shell, top] = [Is::Surface, Is::Shell, Is::Top].map(|i| w.new(i));
        (w.surface, w.shell, w.top) = (surface, shell, top);
        let (compositor, base) = (w.the(Is::Compositor)?, w.the(Is::Base)?);
        w.the(Is::Shm)?;
        w.out.ask(compositor, 0, [U(surface)]);
        w.out.ask(base, 2, [U(shell), U(surface)]);
        w.out.ask(shell, 1, [U(top)]);
        w.out.ask(top, 2, [S(title)]);
        w.out.ask(top, 3, [S(id)]);
        w.out.ask(top, 8, [I(240), I(200)]);
        if let Some(seat) = w.the(Is::Seat) {
            if let Some(m) = w.the(Is::Data) { w.clipboard = w.new(Is::Clipboard); w.out.ask(m, 1, [U(w.clipboard), U(seat)]) }
            if let Some(m) = w.the(Is::Texts) { w.text = w.new(Is::Text); w.out.ask(m, 1, [U(w.text), U(seat)]) }
            if let Some(m) = w.the(Is::Tablets) { let p = w.new(Is::Pens); w.out.ask(m, 0, [U(p), U(seat)]) }
        }
        // a picture of the exact size of the glass, whatever the person has made of the units
        if let (Some(views), Some(scales)) = (w.the(Is::Views), w.the(Is::Scales)) {
            w.view = w.new(Is::View);
            w.out.ask(views, 1, [U(w.view), U(surface)]);
            let s = w.new(Is::Scale);
            w.out.ask(scales, 1, [U(s), U(surface)]);
        }
        w.out.ask(surface, 6, []);
        if let Some(t) = sys::env(c"XDG_ACTIVATION_TOKEN") { w.raise(t.to_str().unwrap_or("")) }
        while w.shown.0 == 0 { if !w.step(said) { return None } }
        Some(w)
    }
    /// Sends what there is to send, and waits for what comes.
    fn step(&mut self, said: &mut Vec<Said>) -> bool { if !self.send() { return false } sys::wait(&[(&self.sock, false)], 5000) != 0 && self.hear(said) }
    fn new(&mut self, is: Is) -> u32 {
        let id = self.free.pop().unwrap_or(self.is.len() as u32);
        if let Some(i) = self.is.get_mut(id as usize) { *i = is } else { self.is.add(is); }
        id
    }
    /// The next of what was handed over beside the messages.
    fn handed(&mut self) -> Option<Fd> { let mut all = core::mem::take(&mut self.with).into_iter(); let f = all.next(); self.with = carb::gather(all); f }
    /// A thing of the desktop, if it has it.
    fn the(&self, is: Is) -> Option<u32> { WANTED.iter().zip(self.has).find(|(w, _)| w.2 == is).map(|(_, id)| id).filter(|id| *id != 0) }
    fn px(&self, v: i32) -> i32 { (v * self.scale + 60) / 120 }
    /// The place of the mouse in the window, in pixels.
    fn spot(&self, x: i32, y: i32) -> (i32, i32) { let r = self.rim.wide; (fixed(x, self.scale) - r, fixed(y, self.scale) - r) }
    /// The window in pixels.
    fn window(&self) -> (i32, i32) { (self.px(self.size.0), self.px(self.size.1)) }
    /// `false`: it is as it was.
    fn sized(&mut self, said: &mut Vec<Said>) -> bool {
        self.rim = if self.stuck { Rim::default() } else { Rim::new(self.scale) };
        let ((w, h), now) = (self.window(), (self.size.0, self.size.1, self.scale, self.stuck));
        if now == self.shown { return false }
        let scale = self.shown.2;
        self.shown = now;
        if scale != self.scale { said.add(Said::Dp((self.scale * 256 / 120) as u32)); }
        said.add(Said::Is(Event::Size(w, h, self.most)));
        // the edge is part of the picture but not of the window
        let m = if self.stuck { 0 } else { Rim::UNITS };
        self.out.ask(self.shell, 3, [I(m), I(m), I(self.size.0), I(self.size.1)]);
        if self.view != 0 { self.out.ask(self.view, 2, [I(self.size.0 + 2 * m), I(self.size.1 + 2 * m)]) }
        let hold = if self.stuck { 0 } else { HOLD };
        self.region(5, [m - hold, m - hold, self.size.0 + 2 * hold, self.size.1 + 2 * hold]);
        let round = if self.stuck { 0 } else { Rim::ROUND };
        self.region(4, [m, m + round, self.size.0, self.size.1 - 2 * round]);
        true
    }
    /// What of the surface takes the mouse (5), or hides what is behind it (4).
    fn region(&mut self, what: u16, r: [i32; 4]) {
        let Some(c) = self.the(Is::Compositor) else { return };
        let id = self.new(Is::Region);
        self.out.ask(c, 1, [U(id)]);
        self.out.ask(id, 1, r.map(I));
        self.out.ask(self.surface, what, [U(id)]);
        self.out.ask(id, 0, []);
    }
    fn hear(&mut self, said: &mut Vec<Said>) -> bool {
        if !self.sock.take(&mut self.got, &mut self.with) { return false }
        let got = core::mem::take(&mut self.got);
        let mut rest = got.as_slice();
        while let Some((id, what, n, m)) = wire::next(rest) {
            if self.on(id, what, m, said).is_none() { return false }
            rest = rest.get(n..).unwrap_or(&[]);
        }
        self.got.add(rest);
        true
    }
    /// `None`: the desktop ends it.
    fn on(&mut self, id: u32, what: u16, mut m: In<'_>, said: &mut Vec<Said>) -> Option<()> {
        // the offers of a clipboard have numbers of the other side, and so have pens
        if let Some(i) = self.pens.iter().position(|p| p.0 == id) { self.penned(i, what, m, said); return Some(()) }
        if GIVES && id >= 0xff00_0000 {
            let o = self.offers.iter_mut().find(|o| o.id == id);
            if what == 0 { let t = m.s(); if let Some(o) = o { o.files |= cfg!(feature = "drops") && t == crate::LIST; let best = TEXTS.iter().position(|k| Some(*k) == o.text).unwrap_or(9); if let Some(t) = TEXTS.iter().take(best).find(|k| **k == t) { o.text = Some(t) } } } else if what == 2 && let Some(o) = o { o.way = m.u() }
            return Some(())
        }
        match (self.is.get(id as usize).copied().unwrap_or(Is::Nothing), what) {
            (Is::Display, 0) => return None,
            (Is::Display, 1) => { let gone = m.u(); if let Some(i) = self.is.get_mut(gone as usize) { *i = Is::Nothing; self.free.add(gone); } }
            (Is::Registry, 0) => {
                let (name, kind, version) = (m.u(), m.s(), m.u());
                if let Some((i, (_, most, is))) = WANTED.iter().enumerate().find(|(_, w)| w.0 == kind) && *is != Is::Nothing && self.has.get(i) == Some(&0) {
                    let (id, version) = (self.new(*is), version.min(*most));
                    if let Some(h) = self.has.get_mut(i) { *h = id }
                    self.out.ask(self.registry(), 0, [U(name), S(kind), U(version), U(id)]);
                }
            }
            (Is::Sync, 0) => self.known = true,
            (Is::Base, 0) => { let n = m.u(); self.out.ask(id, 3, [U(n)]) }
            (Is::Top, 0) => {
                let (w, h, states) = (m.i(), m.i(), m.bytes());
                let has = |n: u32| states.as_chunks::<4>().0.iter().any(|s| u32::from_le_bytes(*s) == n);
                self.most = has(1) || has(2);
                #[cfg(feature = "full")] said.add(Said::Full(has(2)));
                self.stuck = self.most || (5..=8).any(has);
                // 0: that is for us to say
                let [w, h] = [(w, self.loose.0), (h, self.loose.1)].map(|(v, own)| if v > 0 { v.min(1 << 13) } else { own });
                self.next = Some((w, h));
                said.add(Said::Is(Event::Front(has(4))));
            }
            (Is::Top, 1) => { said.add(Said::Close); }
            (Is::Shell, 0) => {
                let serial = m.u();
                if let Some(s) = self.next.take() { self.size = s; if !self.stuck { self.loose = s } }
                self.out.ask(id, 4, [U(serial)]);
                // the desktop hears of it with the next picture; if there is nothing new to show, at once
                if self.sized(said) { self.waits = false } else { self.out.ask(self.surface, 6, []) }
            }
            (Is::Scale, 0) => { self.scale = (m.u() as i32).max(60).min(1200); if self.shown.0 != 0 { self.sized(said); } }
            (Is::Frame, 0) => self.waits = false,
            (Is::Token, 0) => { let t = m.s(); self.out.ask(id, 4, []); if !t.is_empty() { self.raise(t) } }
            (Is::Buffer, 0) => if let Some(b) = self.pool.iter_mut().flat_map(|p| &mut p.buffers).find(|b| b.id == id) { b.busy = false },
            (Is::Seat, 0) => self.seat(id, m.u(), said),
            (Is::Gone, 0) => { self.handed(); }
            (Is::Mouse, _) => self.moused(what, m, said),
            (Is::Pinch, _) => self.pinched(what, m, said),
            (Is::Keyboard, _) => self.keyed(what, m, said),
            (Is::Fingers, _) => self.touched(what, m, said),
            (Is::Pens, 1) => { let (pen, mut arrow) = (m.u(), 0); if let Some(m) = self.the(Is::Shapes) { arrow = self.new(Is::Nothing); self.out.ask(m, 2, [U(arrow), U(pen)]) } self.pens.add((pen, arrow, false)) }
            (Is::Clipboard, 0) if GIVES => { let id = m.u(); self.offers.add(Offer { id, ..Offer::default() }); }
            // another program drags something: over the window, away again, let go of
            (Is::Clipboard, 1) if cfg!(feature = "drops") => { let (serial, _, _, _, id) = (m.u(), m.u(), m.u(), m.u(), m.u()); self.drag = Some((id, serial)); self.takes() }
            // GNOME takes a late "no" of the window it came from for ours
            (Is::Clipboard, 3) if cfg!(feature = "drops") => self.takes(),
            (Is::Clipboard, 2) if GIVES => if let Some(o) = self.let_go() { self.out.ask(o.id, 2, []) },
            (Is::Clipboard, 4) if GIVES => if let Some(o) = self.let_go() { if o.files && o.way & 3 != 0 { self.fetch(o.id, crate::LIST, true) } else { self.out.ask(o.id, 2, []) } },
            (Is::Clipboard, 5) if GIVES => {
                let now = m.u();
                self.offer = Some(now).filter(|n| *n != 0);
                for o in core::mem::take(&mut self.offers) { if o.id == now || self.drag.is_some_and(|d| d.0 == o.id) { self.offers.add(o); } else { self.out.ask(o.id, 2, []) } }
            }
            (Is::Source, 1) if carb::WRITES => {
                if let (Some(to), Some((mine, t))) = (self.handed(), &self.mine) && *mine == id { let mut b = Vec::new(); b.add(t.as_bytes()); sys::aside(alloc::boxed::Box::new(move || { to.put(&b); })) }
            }
            (Is::Source, 2) if carb::WRITES => { self.out.ask(id, 1, []); if self.mine.as_ref().is_some_and(|m| m.0 == id) { self.mine = None } }
            (Is::Text, _) if carb::WRITES => self.composed(what, m, said),
            _ => {}
        }
        Some(())
    }
    fn registry(&self) -> u32 { 2 }
    /// Files we take, and as a copy.
    fn takes(&mut self) { if let Some((id, serial)) = self.drag && self.offers.iter().any(|o| o.id == id && o.files) { self.out.ask(id, 0, [U(serial), S(crate::LIST)]); self.out.ask(id, 4, [U(1), U(1)]) } }
    /// What was dragged over the window, taken out of what is offered.
    fn let_go(&mut self) -> Option<Offer> {
        let ((id, _), mut mine) = (self.drag.take()?, None);
        for o in core::mem::take(&mut self.offers) { if o.id == id { mine = Some(o) } else { self.offers.add(o); } }
        mine
    }
    /// Has what is offered sent to us.
    fn fetch(&mut self, id: u32, kind: &str, dropped: bool) {
        let Some((from, to)) = Fd::pipe() else { return };
        self.out.ask(id, 1, [S(kind), Arg::Fd(to)]);
        // who has not sent all by now is not waited for any more
        if let Some((_, _, Some(old))) = self.reads.replace((from, Vec::new(), dropped.then_some(id))) { self.out.ask(old, 2, []) }
    }
    /// A mouse, a keyboard or a glass was plugged in, or pulled out in the middle of whatever it was doing.
    fn seat(&mut self, seat: u32, can: u32, said: &mut Vec<Said>) {
        // each says itself with which word it is let go of; a desktop that has no such word has none of our windows either
        for (bit, is, ask, over) in [(1, Is::Mouse, 0, 1), (2, Is::Keyboard, 1, 0), (4, Is::Fingers, 2, 0)] {
            let is_here = self.is.contains(&is);
            if (can & bit != 0) == is_here { continue }
            if is_here {
                for of in if is == Is::Mouse { [Is::Shape, Is::Pinch, is] } else { [is; 3] } { self.release(of, if of == is { over } else { 0 }) }
                match is {
                    Is::Mouse => { (self.shape, self.pressed, self.over) = (0, 0, Over::Out); for e in [Event::Finger(Touch::Cancel, MOUSE, 0, 0, sys::now()), Event::Over(None), Event::Left] { said.add(Said::Is(e)); } }
                    Is::Keyboard => { self.held = None; let group = self.keys.state().1; self.keys.hold(0, group) }
                    _ => self.touched(4, In(&[]), said),
                }
                continue
            }
            let id = self.new(is);
            self.out.ask(seat, ask, [U(id)]);
            if is != Is::Mouse { continue }
            if let Some(m) = self.the(Is::Shapes) { self.shape = self.new(Is::Shape); self.out.ask(m, 1, [U(self.shape), U(id)]) }
            if let Some(m) = self.the(Is::Pinches) { let p = self.new(Is::Pinch); self.out.ask(m, 1, [U(p), U(id)]) }
        }
    }
    /// Its number is free again when the desktop says so.
    fn release(&mut self, what: Is, word: u16) { if let Some((id, i)) = self.is.iter_mut().enumerate().find(|(_, i)| **i == what) { *i = if what == Is::Keyboard { Is::Gone } else { Is::Nothing }; self.out.ask(id as u32, word, []) } }
    /// What is at this place of the surface.
    fn over(&self, (x, y): (i32, i32)) -> Over {
        let (w, h) = self.window();
        if self.stuck || (0..w).contains(&x) && (0..h).contains(&y) { return if y < self.px(32) { Over::Strip } else { Over::App } }
        // a corner is easier to take hold of than it is wide
        let c = self.px(2 * HOLD);
        Over::Edge(if y < c { 1 } else if y >= h - c { 2 } else { 0 } | if x < c { 4 } else if x >= w - c { 8 } else { 0 })
    }
    fn moused(&mut self, what: u16, mut m: In<'_>, said: &mut Vec<Said>) {
        match what {
            0 | 2 => {
                if what == 0 { self.came = m.u(); }
                // of coming in the desktop says which window, and not when
                let first = m.u();
                let now = if what == 0 { sys::now() } else { first };
                self.at = self.spot(m.i(), m.i());
                let over = self.over(self.at);
                if over != self.over || what == 0 { self.over = over; said.add(Said::Shape); }
                said.add(Said::Is(match over { Over::Edge(_) if self.pressed == 0 => Event::Left, _ => Event::Mouse(self.at.0, self.at.1, now) }));
                if over == Over::Strip && self.pressed == 0 { said.add(Said::Strip(self.at)); }
            }
            1 => { self.over = Over::Out; said.add(Said::Is(Event::Over(None))); said.add(Said::Is(Event::Left)); }
            3 => {
                self.serial = m.u();
                let (now, key, down) = (m.u(), m.u(), m.u() == 1);
                self.pressed = if down { self.pressed + 1 } else { self.pressed.saturating_sub(1) };
                said.add(match (self.over, key, down) {
                    (Over::Edge(e), 0x110, true) => { if let Some(s) = self.the(Is::Seat) { self.pressed = 0; self.out.ask(self.top, 6, [U(s), U(self.serial), U(e)]) } return }
                    (Over::Strip, _, true) => Said::Press { at: self.at, now, menu: key != 0x110 },
                    (_, 0x110, true) => Said::Is(Event::Finger(Touch::Press(self.keys.holds().shift), MOUSE, self.at.0, self.at.1, now)),
                    (_, 0x110, false) => Said::Is(Event::Finger(Touch::Up, MOUSE, self.at.0, self.at.1, now)),
                    (_, 0x111, false) => Said::Is(Event::Finger(Touch::Menu, MOUSE, self.at.0, self.at.1, now)),
                    _ => return,
                });
            }
            // a pad says how far, a wheel how much of a step
            4 => { let (_, axis, v) = (m.u(), m.u(), m.i()); if let Some(w) = self.wheel.get_mut(axis as usize) { *w += v * STEP / 100 } }
            8 => { let (axis, n) = (m.u(), m.i()); if let Some(w) = self.notches.get_mut(axis as usize) { *w += n * STEP } }
            9 => { let (axis, n) = (m.u(), m.i()); if let Some(w) = self.notches.get_mut(axis as usize) { *w += n } }
            5 => {
                let (mut by, notches) = ([0; 2], core::mem::take(&mut self.notches));
                if notches != [0; 2] { (by, self.wheel) = (notches, [0; 2]) } else { by.iter_mut().zip(&mut self.wheel).for_each(|(b, w)| { *b = *w / 256; *w %= 256 }) }
                let h = self.keys.holds();
                if h.shift && by[1] == 0 { by.swap(0, 1) }
                // up is away from the person: there the page goes down
                if by != [0; 2] { said.add(Said::Is(Event::Wheel(self.at.0, self.at.1, by[1], by[0], h.ctrl))); }
            }
            _ => {}
        }
    }
    /// Two fingers on a pad: as a wheel with `Ctrl`.
    fn pinched(&mut self, what: u16, mut m: In<'_>, said: &mut Vec<Said>) {
        if what != 1 { self.ctrl_zoom = 256; return }
        m.u(); m.u(); m.u();
        let scale = m.i().max(1);
        let by = (self.ctrl_zoom - scale) * 2;
        self.ctrl_zoom = scale;
        if by != 0 { said.add(Said::Is(Event::Wheel(self.at.0, self.at.1, 0, by, true))); }
    }
    fn keyed(&mut self, what: u16, mut m: In<'_>, said: &mut Vec<Said>) {
        match what {
            0 => {
                let (kind, n) = (m.u(), m.u() as usize);
                let Some(f) = self.handed() else { return };
                if kind == 1 && let Some(b) = f.all(n) && let Some(k) = core::str::from_utf8(&b).ok().and_then(|t| Keys::read(t.trim_end_matches('\0'))) { self.keys = k }
            }
            1 => self.serial = m.u(),
            2 => self.held = None,
            3 => {
                self.serial = m.u();
                let (_, code, down) = (m.u(), m.u() + 8, m.u() == 1);
                if !down { if self.held.is_some_and(|h| h.0 == code) { self.held = None } return }
                if self.types(code, said) && self.repeats.1 > 0 { self.held = Some((code, sys::now().wrapping_add(self.repeats.0))) }
            }
            4 => { m.u(); let (a, b, c, group) = (m.u(), m.u(), m.u(), m.u()); self.keys.hold(a | b | c, group) }
            5 => { let (rate, wait) = (m.i(), m.i()); self.repeats = (wait.max(1) as u32, 1000u32.checked_div(rate.max(0) as u32).unwrap_or(0)) }
            _ => {}
        }
    }
    fn types(&mut self, code: u32, said: &mut Vec<Said>) -> bool { let t = self.keys.types(code); crate::typed(t, said) }
    fn touched(&mut self, what: u16, mut m: In<'_>, said: &mut Vec<Said>) {
        match what {
            0 => {
                self.serial = m.u();
                let now = m.u();
                m.u();
                let (id, at) = (m.i() + 1, self.spot(m.i(), m.i()));
                // the desktop took it away without a word when it began to move the window
                self.fingers.retain(|f| f.0 != id);
                self.fingers.add((id, at.0, at.1));
                said.add(match self.over(at) {
                    Over::Strip => { self.strip = Some(id); Said::Press { at, now, menu: false } }
                    Over::Edge(e) => { if let Some(s) = self.the(Is::Seat) { self.out.ask(self.top, 6, [U(s), U(self.serial), U(e)]) } return }
                    _ => Said::Is(Event::Finger(Touch::Down, id, at.0, at.1, now)),
                });
            }
            1 | 2 => {
                if what == 1 { self.serial = m.u(); }
                let now = m.u();
                let id = m.i() + 1;
                let Some(i) = self.fingers.iter().position(|f| f.0 == id) else { return };
                let at = if what == 2 { self.spot(m.i(), m.i()) } else { self.fingers.get(i).map_or((0, 0), |f| (f.1, f.2)) };
                // a finger on a button of the window is its mouse
                let who = if self.strip == Some(id) { MOUSE } else { id };
                if what == 2 { if let Some(f) = self.fingers.get_mut(i) { *f = (id, at.0, at.1) } }
                else { self.fingers.swap_remove(i); if who == MOUSE { self.strip = None } }
                said.add(Said::Is(if what == 1 { Event::Finger(Touch::Up, who, at.0, at.1, now) } else if who == MOUSE { Event::Mouse(at.0, at.1, now) } else { Event::Finger(Touch::Move, id, at.0, at.1, now) }));
            }
            4 => { self.fingers.clear(); self.strip = None; said.add(Said::Is(Event::Finger(Touch::Cancel, -1, 0, 0, sys::now()))); }
            _ => {}
        }
    }
    /// A desktop leaves a pen to the window. Where it touches it is a finger, and over the glass a mouse.
    fn penned(&mut self, i: usize, what: u16, mut m: In<'_>, said: &mut Vec<Said>) {
        let (Some((id, arrow, rubber)), p) = (self.pens.get_mut(i), &mut self.pen) else { return };
        match what {
            0 => *rubber = m.u() == 0x141,
            5 => { let id = *id; self.out.ask(id, 1, []); self.pens.retain(|p| p.0 != id) }
            6 => { p.near = true; p.arrow = (core::mem::replace(&mut self.shape, *arrow), core::mem::replace(&mut self.came, m.u())); self.over = Over::Out }
            7 => p.near = false,
            8 => { p.serial = m.u(); p.down = true }
            9 => p.down = false,
            10 => p.at = [m.u(), m.u()],
            11 => p.press = m.u(),
            // the button at its side
            17 => { p.serial = m.u(); p.button |= m.u() == 0x14b && m.u() == 0 }
            18 => {
                let (now, [x, y], serial) = (m.u(), p.at, p.serial);
                let (was, down, near, button) = (core::mem::replace(&mut p.was, p.down), p.down, p.near, core::mem::take(&mut p.button));
                #[cfg(feature = "pen")] crate::parts::pressed(now, if down { (p.press * 255 / 65_535).max(1) as u8 } else { 0 }, *rubber);
                let words: &[u32] = match (was, down) { (false, true) => &[serial, now, 0, PEN, x, y], (true, true) => &[now, PEN, x, y], (true, false) => &[serial, now, PEN], _ => &[now, x, y] };
                if was || down { self.touched(if !was { 0 } else if down { 2 } else { 1 }, In(&wire::words(words)), said) } else if near { self.moused(2, In(&wire::words(words)), said) }
                if button { self.moused(3, In(&wire::words(&[serial, now, 0x111, 0])), said) }
                if !near { (self.shape, self.came) = self.pen.arrow; self.moused(1, In(&[]), said) }
            }
            _ => {}
        }
    }
    fn composed(&mut self, what: u16, mut m: In<'_>, said: &mut Vec<Said>) {
        match what {
            0 | 1 => { if what == 1 { self.hush() } self.ime = Ime::default(); said.add(Said::Asks(what == 0)); }
            2 => { let t = carb::own(m.s()); self.ime.mark = Some((t, [m.i(), m.i()])) }
            3 => self.ime.put = Some(carb::own(m.s())),
            4 => self.ime.cut = [m.u(), m.u()],
            5 => { let (mark, put, cut) = (self.ime.mark.take(), self.ime.put.take(), core::mem::take(&mut self.ime.cut)); said.add(Said::Composed { mark, put, cut }); }
            _ => {}
        }
    }
    /// Without a word we ask for one ourselves: that only says that the window wants to be looked at, and the desktop decides.
    fn raise(&mut self, token: &str) {
        let Some(a) = self.the(Is::Activation) else { return };
        if !token.is_empty() { return self.out.ask(a, 2, [S(token), U(self.surface)]) }
        let t = self.new(Is::Token);
        self.out.ask(a, 1, [U(t)]);
        self.out.ask(t, 2, [U(self.surface)]);
        self.out.ask(t, 3, []);
    }
    fn fresh(&mut self, w: i32, h: i32) -> Option<Pool> {
        let n = (w as usize).checked_mul(h as usize)?;
        let mut mem = Shared::new(n * 2)?;
        for half in mem.px().chunks_exact_mut(n.max(1)) { self.rim.around(half, w, h) }
        let shm = self.the(Is::Shm)?;
        let id = self.new(Is::Pool);
        let fd = mem.fd.take()?;
        self.out.ask(shm, 0, [U(id), Arg::Fd(fd), I(n as i32 * 8)]);
        let buffers = [0, 1].map(|i| { let b = self.new(Is::Buffer); self.out.ask(id, 0, [U(b), I(i * n as i32 * 4), I(w), I(h), I(w * 4), U(0)]); Buffer { id: b, busy: false, old: Rect::new(0, 0, w, h) } });
        self.out.ask(id, 1, []);
        Some(Pool { mem, buffers, w, h })
    }
    /// No field is written into any more.
    fn hush(&mut self) { if core::mem::take(&mut self.ime).on { self.out.ask(self.text, 2, []); self.out.ask(self.text, 7, []); } }
}
impl Host for Wayland {
    fn sock(&self) -> &Fd { &self.sock }
    fn more(&self) -> Option<&Fd> { self.reads.as_ref().map(|r| &r.0) }
    fn hears(&mut self, said: &mut Vec<Said>) -> bool { self.hear(said) }
    fn has_more(&mut self, said: &mut Vec<Said>) {
        let Some((f, b, of)) = &mut self.reads else { return };
        while let Some(n) = f.read(b) {
            // whoever says more than anybody has written is not heard to the end, and has said nothing
            let long = b.len() > MOST;
            if n > 0 && !long { continue }
            if let Some(id) = of { self.out.ask(*id, 3, []); self.out.ask(*id, 2, []); if !long { crate::dropped(b) } } else if !long { said.add(Said::Paste(crate::utf8(b))); }
            self.reads = None;
            return
        }
    }
    fn send(&mut self) -> bool { self.sock.send(&mut self.out.bytes, &mut self.out.with) }
    fn stuffed(&self) -> bool { !self.out.bytes.is_empty() }
    fn repeats(&mut self, now: u32, said: &mut Vec<Said>) -> Option<u32> {
        let (code, due) = self.held?;
        if due.wrapping_sub(now) as i32 <= 0 { self.types(code, said); self.held = Some((code, now.wrapping_add(self.repeats.1))) }
        self.held.map(|h| h.1)
    }
    fn ready(&self) -> bool {
        let ((w, h), r) = (self.window(), 2 * self.rim.wide);
        !self.waits && self.pool.as_ref().is_none_or(|p| (p.w, p.h) != (w + r, h + r) || p.buffers.iter().any(|b| !b.busy))
    }
    fn put(&mut self, s: &Screen, part: Rect, own: Rect, bits: &[u32]) {
        let r = self.rim.wide;
        let (w, h) = (s.w() + 2 * r, s.h() + 2 * r);
        if self.pool.as_ref().is_none_or(|p| (p.w, p.h) != (w, h)) { let p = self.fresh(w, h); self.last = core::mem::replace(&mut self.pool, p) }
        let Some(p) = &mut self.pool else { return };
        for b in &mut p.buffers { b.old = b.old.join(part) }
        let Some(i) = p.buffers.iter().position(|b| !b.busy) else { return };
        let (all, Some(b)) = ((w * h) as usize, p.buffers.get_mut(i)) else { return };
        b.busy = true;
        let old = core::mem::replace(&mut b.old, Rect::ZERO).meet(s.window());
        let id = b.id;
        if let Some(px) = p.mem.px().get_mut(i * all..(i + 1) * all) { crate::copy(px, w, (r, r), s, old, own, bits); self.rim.corners(px, w, h, old) }
        self.out.ask(self.surface, 1, [U(id), I(0), I(0)]);
        self.out.ask(self.surface, 9, [I(old.x + r), I(old.y + r), I(old.w), I(old.h)]);
        if self.last.is_some() { self.out.ask(self.surface, 9, [I(0), I(0), I(w), I(h)]) }
        let f = self.new(Is::Frame);
        self.out.ask(self.surface, 3, [U(f)]);
        self.out.ask(self.surface, 6, []);
        self.waits = true;
        if let Some(l) = self.last.take() { for b in l.buffers { self.out.ask(b.id, 0, []) } }
    }
    /// The line around it is dark either way.
    fn frame(&mut self, _: bool) {}
    fn does(&mut self, b: Button) -> bool {
        match b { Button::Least => self.out.ask(self.top, 13, []), Button::Most => self.out.ask(self.top, if self.most { 10 } else { 9 }, []), Button::Close => return false }
        true
    }
    fn moves(&mut self) { if let Some(s) = self.the(Is::Seat) { self.pressed = 0; self.out.ask(self.top, 5, [U(s), U(self.serial)]) } }
    fn menu(&mut self, (x, y): (i32, i32)) {
        let r = self.rim.wide;
        if let Some(s) = self.the(Is::Seat) { let at = |v: i32| (v + r) * 120 / self.scale.max(1); self.pressed = 0; self.out.ask(self.top, 4, [U(s), U(self.serial), I(at(x) - if self.stuck { 0 } else { Rim::UNITS }), I(at(y) - if self.stuck { 0 } else { Rim::UNITS })]) }
    }
    fn shape(&mut self, text: bool) {
        if self.shape == 0 { return }
        let s = match self.over { Over::Out => return, Over::Edge(e) => match e { 1 => 19, 2 => 22, 4 => 25, 8 => 18, 5 => 21, 9 => 20, 6 => 24, 10 => 23, _ => 1 }, Over::App if text => 9, _ => 1 };
        self.out.ask(self.shape, 1, [U(self.came), U(s)]);
    }
    fn take(&mut self, t: String) {
        if !carb::WRITES { return }
        let Some(m) = self.the(Is::Data) else { return };
        let id = self.new(Is::Source);
        self.out.ask(m, 0, [U(id)]);
        for k in TEXTS { self.out.ask(id, 0, [S(k)]) }
        self.out.ask(self.clipboard, 1, [U(id), U(self.serial)]);
        self.mine = Some((id, t));
    }
    fn give(&mut self, said: &mut Vec<Said>) {
        if !carb::WRITES { return }
        // to ask oneself through the kernel would be to wait for oneself
        if let Some((_, t)) = &self.mine { said.add(Said::Paste(carb::own(t))); return }
        let Some((id, kind)) = self.offers.iter().find(|o| Some(o.id) == self.offer).and_then(|o| Some((o.id, o.text?))) else { return };
        self.fetch(id, kind, false)
    }
    fn writes(&mut self, w: Option<Writes<'_>>) {
        if !carb::WRITES || self.text == 0 { return }
        let Some(w) = w else {
            self.hush();
            return
        };
        // no more than 4000 bytes are heard: what is near the cursor
        let [from, to] = [w.at[0], w.at[1]].map(|i| crate::byte(w.text, i));
        let mut start = to.saturating_sub(1500);
        while !w.text.is_char_boundary(start) { start += 1 }
        let mut end = (to + 1500).min(w.text.len());
        while !w.text.is_char_boundary(end) { end -= 1 }
        let near = w.text.get(start..end).unwrap_or("");
        let at = [to - start, from.max(start).min(end) - start];
        let same = self.ime.told.as_ref().is_some_and(|t| t.0 == near && t.1 == at && t.2 == w.cursor);
        if self.ime.on && same { return }
        if !self.ime.on { self.out.ask(self.text, 1, []) }
        self.out.ask(self.text, 3, [S(near), I(at[0] as i32), I(at[1] as i32)]);
        self.out.ask(self.text, 5, [U(0), U(0)]);
        let (c, m) = (w.cursor, if self.stuck { 0 } else { Rim::UNITS });
        let unit = |v: i32| v * 120 / self.scale.max(1);
        self.out.ask(self.text, 6, [I(unit(c.x) + m), I(unit(c.y) + m), I(unit(c.w).max(1)), I(unit(c.h))]);
        self.out.ask(self.text, 7, []);
        let mut t = String::new();
        t.add(near);
        self.ime = Ime { on: true, told: Some((t, at, w.cursor)), ..Ime::default() };
    }
    fn raise(&mut self, token: &str) { Wayland::raise(self, token) }
    #[cfg(feature = "full")] fn full(&mut self, on: bool) { if on { self.out.ask(self.top, 11, [U(0)]) } else { self.out.ask(self.top, 12, []) } }
    #[cfg(feature = "parts")]
    fn lit(&mut self, on: bool) -> bool {
        let Some(m) = self.the(Is::Idles) else { return false };
        if on { let id = self.new(Is::Idle); self.out.ask(m, 1, [U(id), U(self.surface)]) }
        else { self.release(Is::Idle, 0) }
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// A desktop that has no size for the window (0 by 0) lets it be as large as it was before it filled the screen.
    #[test]
    fn a_window_that_is_let_go_is_as_large_as_before() {
        let (ours, desk) = crate::tests::two("carb.trial.size");
        let mut w = Wayland::with(ours);
        let (top, shell) = (w.new(Is::Top), w.new(Is::Shell));
        let mut size = |wide: u32, high: u32, states: &[u32]| {
            let mut all = [wide, high, states.len() as u32 * 4].to_vec();
            all.extend(states);
            let mut o = Out::default();
            o.ask(top, 0, all.into_iter().map(U));
            o.ask(shell, 0, [U(1)]);
            assert!(desk.put(&o.bytes));
            assert!(w.step(&mut Vec::new()));
            w.size
        };
        assert_eq!([size(0, 0, &[]), size(500, 600, &[4]), size(1920, 1080, &[1, 4]), size(0, 0, &[4]), size(0, 0, &[])], [(400, 720), (500, 600), (1920, 1080), (500, 600), (500, 600)]);
    }
}
