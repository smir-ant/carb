//! What an app is, and a window that runs one. A shell of a system only carries events in and pixels out.
use crate::{Act, Canvas, Build, Does, Drawing, Env, Hold, Key, Look, Rect, Screen, Touch, Ui, layout::Spot, put_in, shown, touch::Want};
use alloc::{string::String, vec::Vec};
use core::{marker::PhantomData, mem::ManuallyDrop};

/// An app: a state, what can happen to it, and what of it is seen. All that an app says of itself to carb is here.
pub trait App: Sized + 'static {
    /// What a touch means. Comparable: a finger that comes up over something else than it went down on sends nothing.
    type Msg: Copy + PartialEq + 'static;
    /// Its colours and letters.
    fn look() -> &'static Look;
    /// Runs once.
    fn screen(u: &mut Build<Self, (), Self::Msg>);
    /// Something has happened: the only place where the state changes. The screen is asked again afterwards by itself.
    fn update(&mut self, m: Self::Msg);
    /// What a key means now that no field has taken it, and no `sheet` for `Back`; `None` leaves it to the system (`Back` then
    /// closes the app).
    fn key(&self, _: Key, _: Hold) -> Option<Self::Msg> { None }
    /// Dark or light, given what the system asks for. Called before every frame.
    fn dark(&mut self, system: bool) -> bool { system }
    /// The date where the person is, as a number of days since 1 January 1970. Told before the first frame and whenever it
    /// changes.
    fn today(&mut self, _: u32) {}
    /// A part of the system the app has taken (a sensor, a notice that was opened) has something new: the screen asks for
    /// it by itself, and what is to be done about it is done here.
    fn news(&mut self) {}
}
/// What is being written, for the keyboard of a system. `at`: the selection and what is still composed, in halves of
/// UTF-16: where it began, where the cursor is, from, to. `cursor`: its place in the window. `sends`: Enter ends the writing.
/// `field`: which one it is.
#[doc(hidden)] pub struct Writes<'a> { pub field: u32, pub text: &'a str, pub at: [usize; 4], pub cursor: Rect, pub sends: bool }
/// What the clipboard of the system is asked for: to take this, or to give what it has (`Live::paste` brings it).
#[doc(hidden)] pub enum Clip { Take(String), Give }

/// What is to be written on the disk. A test does not need it: `carb_laws::Disk` does.
#[doc(hidden)] pub struct Job { /** instead of all that is there; else behind it */ pub whole: bool, /** what */ pub bytes: Vec<u8> }
/// Who takes care of what an app keeps between its runs. `()`: it keeps nothing. The core only passes the word on.
#[doc(hidden)] pub trait Keeper<A>: 'static {
    /// What is to be written now; until it is said how that went (`saved`) nothing more is asked for.
    fn job(_: &mut A) -> Option<Job> { None }
    /// What was given to be written is on the disk, or is not.
    fn saved(_: &mut A, _: bool) {}
    /// Another window of the app has written this.
    fn heard(_: &mut A, _: &Job) {}
}
impl<A> Keeper<A> for () {}

/// A screen of the app as it is now, laid out aside: for a widget. The system has the fingers there; it is told what answers
/// one, and where.
#[doc(hidden)] pub struct Aside<A: App> { ui: Ui<A, A::Msg>, e: Env }
/// What answers a tap: where it is, its name, what it sends now.
#[doc(hidden)] pub struct Place<M> { pub r: Rect, pub name: [u32; 3], pub sends: M }
impl<A: App> Aside<A> {
    /// Laid out for such a size and theme.
    pub fn new(app: &A, screen: fn(&mut Build<A, (), A::Msg>), e: Env) -> Self { shown::back(); let mut ui = Ui::new(screen); ui.update(app, e); Aside { ui, e } }
    /// All of it in one number: it looks the same as long as this is the same.
    pub fn looks(&self) -> u64 { self.ui.looks() }
    /// The same of a part of it: equal, and so is the picture, however far below or above it was.
    pub fn looks_in(&self, part: Rect) -> u64 { self.ui.looks_in(part) }
    /// `round`: so are its corners.
    pub fn drawing(&mut self, app: &A, part: Rect, round: i32) -> Drawing {
        Drawing::of(part.w, part.h, |px, all| {
            self.ui.paint(app, px, part, part);
            if round > 0 { Canvas::new(px, all, A::look(), false, &mut Default::default()).cut(all, round) }
        })
    }
    /// A finger is put down everywhere in this part: so here answers what would answer in a window. What is thinner than 8 may
    /// be missed: a finger would miss it as well. What lies above comes later.
    pub fn places(&mut self, app: &A, part: Rect) -> Vec<Place<A::Msg>> {
        let (mut all, step) = (Vec::new(), self.e.d(8).max(1));
        self.ui.holds(true);
        for y in (part.y..part.bottom()).step_by(step as usize) {
            let mut x = part.x;
            while x < part.right() { x = self.place(app, (x, y), &mut all).map_or(x + step, |right| right.max(x + 1)) }
        }
        self.ui.holds(false);
        all
    }
    /// The one at this point, with what answers by itself in it. Comes back: how far to the right it goes.
    fn place(&mut self, app: &A, (x, y): (i32, i32), all: &mut Vec<Place<A::Msg>>) -> Option<i32> {
        let (r, at, sends) = self.ui.place(app, x, y)?;
        // the order in which they are painted
        let key = |[list, row, node]: [u32; 3]| (if list == 0 { node } else { list }, row, node);
        let name = [at.list, at.row, at.node];
        if !all.iter().any(|p| p.name == name) {
            let i = all.iter().filter(|p| key(p.name) < key(name)).count();
            put_in(all, i, Place { r, name, sends });
            for p in self.ui.within(app, at) { self.place(app, p, all); }
        }
        Some(r.right())
    }
    /// The first thing from above that moves under a finger: its place, and all that is in it, from where to where in a window so
    /// high that `most` of it is there; what goes further has its end beyond that. From now on it is empty here: the system moves
    /// it over this picture, and a second one below would be seen wherever that does not lie.
    pub fn moves(&mut self, app: &A, screen: fn(&mut Build<A, (), A::Msg>), most: i32) -> Option<(Rect, Self, i32, i32)> {
        let (Env { w, h, .. }, step) = (self.e, self.e.d(8).max(1) as usize);
        let (id, r) = (0..h).step_by(step).find_map(|y| self.ui.moves(w / 2, y))?;
        let mut all = Aside::new(app, screen, Env { h: h + most, ..self.e });
        let Want::All(from, to) = all.ui.pull(Some(id), Want::All(0, 0)) else { return None };
        if from >= to { return None }
        self.ui.empty(id);
        Some((r, all, from, to))
    }
    /// What moves (`moves`), in strips of `step` at least: a home screen takes it only so. By day and by night at once, and both are
    /// cut where the first one may be: nothing that answers a finger is cut in two. Of a tap mostly one strip becomes another
    /// one, so `looks` hears how a picture looks, and only what is not there yet is painted. `gives`: how the two of a strip look,
    /// and what answers there; `false`: no more of them. Comes back: how far it went.
    pub fn strips(app: &A, two: [&mut Self; 2], all: Rect, end: i32, step: i32, mut looks: impl FnMut(u64, &mut dyn FnMut() -> Drawing), mut gives: impl FnMut([u64; 2], Rect, &[Place<A::Msg>]) -> bool) -> i32 {
        let [day, night] = two;
        let (places, mut y) = (day.places(app, all), all.y);
        while y < all.bottom() {
            let mut to = end.min(y + step.max(1));
            while let Some(p) = places.iter().find(|p| p.r.y < to && to < p.r.bottom().min(end)) { to = p.r.bottom().min(end) }
            if to > all.bottom() { break }
            let part = Rect { y, h: to - y, ..all };
            y = to;
            let both = [day.looks_in(part), night.looks_in(part)];
            for (look, a) in both.into_iter().zip([&mut *day, &mut *night]) { looks(look, &mut || a.drawing(app, part, 0)) }
            if !gives(both, part, &places) { break }
        }
        y
    }
    /// What the thing of this name sends now. Nothing is laid out for that.
    pub fn sends(app: &A, screen: fn(&mut Build<A, (), A::Msg>), [list, row, node]: [u32; 3]) -> Option<A::Msg> { Ui::new(screen).sends(app, Spot { list, row, node }) }
}

/// One window: the app, its screen and the picture kept in memory.
#[doc(hidden)] pub struct Window<A: App, K = ()> { app: A, ui: Ui<A, A::Msg>, env: Env, screen: Screen, heard: u32, /** as the app was told it last */ day: u32, _k: PhantomData<K> }
/// The picture after a frame. Only the rows of `changed` differ from the last one.
#[doc(hidden)] pub struct Picture<'a> { pub screen: &'a Screen, pub changed: Rect, /** something still moves: another frame is due at the next refresh */ pub again: bool, /** what is shown changes by itself: a frame is due in so many milliseconds; `u32::MAX`: it does not */ pub wake: u32 }
impl<A: App> Window<A> { /** An app that keeps nothing. */ pub fn new(app: A) -> Self { Window::keeping(app) } }
impl<A: App, K: Keeper<A>> Window<A, K> {
    /// One that keeps something: `K` takes care of it.
    pub fn keeping(app: A) -> Self { Window { app, ui: Ui::new(A::screen), env: Env::EMPTY, screen: Screen::default(), heard: 0, day: 0, _k: PhantomData } }
    /// The state as it is now.
    pub fn app(&self) -> &A { &self.app }
    /// Anything that changes the app from outside a touch: a finished download, a clock. The next frame shows it.
    pub fn change<T>(&mut self, f: impl FnOnce(&mut A) -> T) -> T { f(&mut self.app) }
    /// Something is lit by a press, now or a moment ago.
    pub fn lights(&self) -> bool { self.ui.lights() }
    /// For the laws: how often fingers and keys came to something.
    pub fn heard(&self) -> u32 { self.heard }
    /// For the laws: the visible part of the field that is written in.
    pub fn field(&self) -> Option<Rect> { self.ui.field() }
    /// For the laws: what a finger holds the cursor or the selection by.
    pub fn grips(&self) -> [Rect; 2] { self.ui.grips() }
    /// For the laws: which words of a menu are there, and where.
    pub fn menu(&self) -> Vec<(usize, Rect)> { self.ui.menu() }
    /// For the laws: what is at this point, and whether it answers a tap, a double tap, a finger that rests.
    pub fn answers(&mut self, x: i32, y: i32) -> ([u32; 3], [bool; 3]) { self.ui.answers(&self.app, x, y) }
    /// For the laws: what the finger went down on is still there.
    pub fn stays(&mut self) -> bool { self.ui.stays(&self.app) }
    /// For the laws: a menu is open, or a thing is carried.
    pub fn has_over(&self) -> bool { self.ui.has_over() }
    /// For the laws: nothing moves but what turns.
    pub fn only_turns(&self) -> bool { self.ui.only_turns() }
    /// For the laws: a text that is there and has got no place, and why.
    pub fn squeezed(&mut self) -> Vec<(alloc::string::String, alloc::string::String)> { self.ui.squeezed(&self.app, false) }
    /// Paints a part of the present picture elsewhere, from nothing: a tile, one line of a panel, a check.
    pub fn repaint(&mut self, px: &mut [u32], area: Rect) { self.ui.paint(&self.app, px, area, area) }
    /// For the laws: what is kept of the things below frosted glass is made anew when it is painted next.
    pub fn forget(&mut self) { self.ui.forget() }
    /// For the laws: see `Ui::letters`.
    pub fn letters(&self) -> (usize, usize) { self.ui.letters() }
    /// Does what something came to; `false`: it came to nothing.
    fn does(&mut self, d: Option<Does<A::Msg>>) -> bool {
        match d { Some(Does::Send(m)) => self.app.update(m), Some(Does::Act(a)) => self.ui.act(&mut self.app, a), Some(_) => {} None => return false }
        self.heard += 1;
        true
    }
    /// The app knows what day it is. Gives when to ask again: at its end, and every hour, because the clock on the wall may be changed.
    fn day(&mut self) -> u32 { shown::today().map_or(u32::MAX, |(day, left)| { if day != self.day { self.today(day) } left.min(3_600_000) }) }
    fn rest(&mut self, now: u32) { shown::at(now); let d = self.ui.rest(&self.app, now); self.does(d); }
    /// Nothing of ours is there any more, or it is on its way: the page that would answer now is not seen.
    fn leaves(&mut self) -> bool { self.env.is_bare() && self.ui.back(&self.app).is_none() }
}
/// An app in which something can be written (`Build::write`).
pub trait Acts {
    /// What the menu over a text calls these.
    fn word(&self, a: Act) -> &'static str;
}
macro_rules! live { ($($(#[$says:meta])* fn $does:ident($me:ident: $my:ty $(, $a:ident: $t:ty)*) $(-> $r:ty)?;)*) => {
    /// A window as a shell of a system sees it: whatever the app is, events go in and pixels come out.
    /// A window as a shell knows it, whatever app is in it.
    #[doc(hidden)] pub trait Live { $($(#[$says])* fn $does($me: $my $(, $a: $t)*) $(-> $r)?;)* }
    /// The same of one that lives as long as its program: nobody takes it apart, and the code for that is in no app.
    impl<L: Live> Live for ManuallyDrop<L> { $($(#[$says])* fn $does($me: $my $(, $a: $t)*) $(-> $r)? { L::$does($me $(, $a)*) })* }
} }
/// Where nothing is written nobody has these: a shell asks, and what it would do with the answer goes away as well.
#[cfg(not(feature = "write"))]
#[allow(missing_docs)] impl dyn Live + '_ {
    #[cfg(not(target_arch = "wasm32"))]
    pub fn over(&self) -> u8 { 0 }
    pub fn writes(&mut self) -> Option<Writes<'_>> { None }
    pub fn calls(&mut self) -> bool { false }
    pub fn told(&mut self, _: &str, _: [usize; 4]) {}
    pub fn clip(&mut self) -> Option<Clip> { None }
    pub fn paste(&mut self, _: &str) {}
}
/// And where nothing is kept, not these.
#[cfg(not(feature = "keep"))]
#[allow(missing_docs)] impl dyn Live + '_ {
    pub fn job(&mut self) -> Option<Job> { None }
    pub fn saved(&mut self, _: bool) {}
    pub fn heard(&mut self, _: &Job) {}
}
live! {
    /// Its size, its theme and what of it lies under the bars of the system.
    fn env(self: &Self) -> Env;
    /// All of that has changed, or is said for the first time.
    fn resize(self: &mut Self, e: Env);
    /// The next frame hands out the whole picture (a new surface has none).
    fn lose(self: &mut Self);
    /// `id` tells one finger from another; -1 with `Cancel`: all of them. `now`, here and below: milliseconds of one steady
    /// clock.
    fn touch(self: &mut Self, t: Touch, id: i32, x: i32, y: i32, now: u32);
    /// Moves what is under the point to the side and down, by 1/256 px: a slow finger on a pad turns less than a pixel at a
    /// time. `zooms`: with the key for that, it makes it larger (up) and smaller. `false`: nothing there does that.
    fn wheel(self: &mut Self, x: i32, y: i32, by: (i32, i32), zooms: bool) -> bool;
    /// Where the mouse is; `None`: outside.
    fn mouse(self: &mut Self, at: Option<(i32, i32)>);
    /// The mouse is over a text that can be written (1), over what a press is for (2), or over neither. Only a browser asks for more than the first.
    #[cfg(any(feature = "write", target_arch = "wasm32"))]
    fn over(self: &Self) -> u8;
    /// `false`: nobody has a use for the key now.
    fn key(self: &mut Self, k: Key, h: Hold) -> bool;
    /// The app would use `Back` now: the system must not close it.
    fn holds_back(self: &mut Self) -> bool;
    /// The window lies over another app (`Env::bare`), and nothing is left to be seen in it: it may go.
    fn gone(self: &mut Self) -> bool;
    /// The app draws itself dark: the system's own signs over it must be light.
    fn is_dark(self: &mut Self) -> bool;
    /// For the laws, which have no clock.
    fn today(self: &mut Self, day: u32);
    /// A part of the system has something for the app (`App::news`).
    fn news(self: &mut Self);
    /// What is to be written down now. The shell asks after every event and does it away from the thread that draws, one at
    /// a time; `saved` says how it ended.
    #[cfg(feature = "keep")]
    fn job(self: &mut Self) -> Option<Job>;
    /// How the last `job` has ended.
    #[cfg(feature = "keep")]
    fn saved(self: &mut Self, ok: bool);
    /// Another window of the same app has written this.
    #[cfg(feature = "keep")]
    fn heard(self: &mut Self, j: &Job);
    /// What is being written now; `None`: nothing is.
    #[cfg(feature = "write")]
    fn writes(self: &mut Self) -> Option<Writes<'_>>;
    /// The person has tapped what is being written and wants the keyboard, wherever it is now. Said once.
    #[cfg(feature = "write")]
    fn calls(self: &mut Self) -> bool;
    /// A finger has taken hold of something: a phone answers with a short knock. Said once.
    fn knocks(self: &mut Self) -> bool;
    /// The system's keyboard has this text now, with `at` as in `Writes`. What came of it is in `writes`.
    #[cfg(feature = "write")]
    fn told(self: &mut Self, text: &str, at: [usize; 4]);
    /// The clipboard is wanted. Said once.
    #[cfg(feature = "write")]
    fn clip(self: &mut Self) -> Option<Clip>;
    /// This instead of what is selected.
    #[cfg(feature = "write")]
    fn paste(self: &mut Self, text: &str);
    /// Brings the picture up to date.
    fn frame(self: &mut Self, now: u32) -> Picture<'_>;
    /// The picture as the last frame left it.
    fn picture(self: &Self) -> &Screen;
}
impl<A: App, K: Keeper<A>> Live for Window<A, K> {
    fn env(&self) -> Env { self.env }
    fn resize(&mut self, e: Env) {
        let [t, r, b, l] = e.safe.map(|v| v.max(0).min(1 << 14));
        let e = Env { w: e.w.max(1).min(1 << 14), h: e.h.max(1).min(1 << 14), ..e };
        // whatever a system says, something is left to draw on
        let e = Env { safe: if t + b < e.h && l + r < e.w { [t, r, b, l] } else { [0; 4] }, ..e };
        if (e.w, e.h) != (self.env.w, self.env.h) { self.screen.size(e.w, e.h) }
        self.env = e;
    }
    fn lose(&mut self) { self.ui.lose() }
    fn touch(&mut self, t: Touch, id: i32, x: i32, y: i32, now: u32) {
        self.rest(now);
        if matches!(t, Touch::Down | Touch::Press(_) | Touch::Menu) && self.leaves() { return }
        let d = self.ui.touch(&self.app, t, id, x, y, now);
        self.does(d);
    }
    fn wheel(&mut self, x: i32, y: i32, by: (i32, i32), zooms: bool) -> bool { !self.leaves() && self.ui.wheel(x, y, by, zooms) }
    fn mouse(&mut self, at: Option<(i32, i32)>) { self.ui.mouse(at) }
    #[cfg(any(feature = "write", target_arch = "wasm32"))]
    fn over(&self) -> u8 { self.ui.over }
    fn key(&mut self, k: Key, h: Hold) -> bool {
        if self.leaves() { return false }
        let mut d = self.ui.key(&mut self.app, k, h);
        if d.is_none() && k == Key::Back { d = self.ui.back(&self.app) }
        self.does(d) || self.app.key(k, h).map(|m| self.app.update(m)).is_some()
    }
    fn holds_back(&mut self) -> bool { !self.leaves() && (self.ui.has_over() || self.ui.back(&self.app).is_some() || self.app.key(Key::Back, Hold::default()).is_some()) }
    fn gone(&mut self) -> bool { self.leaves() && !self.ui.lies_over() }
    fn is_dark(&mut self) -> bool { self.app.dark(self.env.dark) }
    fn today(&mut self, day: u32) { self.day = day; self.app.today(day) }
    fn news(&mut self) { self.day(); self.app.news() }
    #[cfg(feature = "keep")]
    fn job(&mut self) -> Option<Job> { K::job(&mut self.app) }
    #[cfg(feature = "keep")]
    fn saved(&mut self, ok: bool) { K::saved(&mut self.app, ok) }
    #[cfg(feature = "keep")]
    fn heard(&mut self, j: &Job) { K::heard(&mut self.app, j) }
    #[cfg(feature = "write")]
    fn writes(&mut self) -> Option<Writes<'_>> { self.ui.writes(&self.app) }
    #[cfg(feature = "write")]
    fn calls(&mut self) -> bool { self.ui.calls() }
    fn knocks(&mut self) -> bool { core::mem::take(&mut self.ui.knocks) }
    #[cfg(feature = "write")]
    fn told(&mut self, text: &str, at: [usize; 4]) { self.ui.told(&mut self.app, text, at) }
    #[cfg(feature = "write")]
    fn clip(&mut self) -> Option<Clip> { self.ui.keep.clip.take() }
    #[cfg(feature = "write")]
    fn paste(&mut self, text: &str) { self.ui.paste(&mut self.app, text) }
    fn frame(&mut self, now: u32) -> Picture<'_> {
        self.rest(now);
        let left = self.day();
        let e = Env { dark: self.is_dark(), ..self.env };
        let (again, wake) = shown::look(now, || self.ui.update(&self.app, e));
        let changed = self.ui.catch_up(&self.app, &mut self.screen);
        for (tell, r) in &self.ui.under { tell(*r) }
        Picture { screen: &self.screen, changed, again, wake: wake.min(left) }
    }
    fn picture(&self) -> &Screen { &self.screen }
}
