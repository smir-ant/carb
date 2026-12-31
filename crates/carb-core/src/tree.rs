//! What a screen function leaves behind: a flat tree, children after their parent.
use crate::{Act, Canvas, Drawing, Face, Grow, Look, Menu, Rect, Role, Value, blur::Frost, canvas::ratio, layout::{Cx, Nodes, Slot, Stays, roll}, list::{List, Part}, motion::{Aim, Edge, Motion}, over::Listed, rare::{Blur, Hands, PAGES, Page}, text::Out, zoom::Zoom};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::{marker::PhantomData, mem::ManuallyDrop};

pub(crate) type Get<S, K, V> = fn(&S, K) -> V;
pub(crate) enum Tint<S, K> { None, Is(Role), By(Get<S, K, Role>) }
impl<S, K: Copy> Tint<S, K> { pub fn of(&self, s: &S, k: K) -> Option<Role> { match self { Tint::None => None, Tint::Is(r) => Some(*r), Tint::By(f) => Some(f(s, k)) } } }
/// What a finger comes to: a message to the app, the wish to write here, something from the menu over a text, a menu that
/// opens, a thing that is taken.
#[derive(Clone, Copy, PartialEq)]
pub enum Does<M> { Send(M), Write, Act(Act), Menu, Carry, /** two fingers */ Zoom, /** it follows the finger along a line */ Along, /** and wherever it goes */ Trace }
/// How a finger, or a mouse, can mean a thing. `Rest`: it was taken and let go where it was.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Way { Tap, Double, Hold, Rest }
/// Does a node answer a finger, and does it light up? `Plain`: it answers only (a field). `Beside`: so does the dark page behind a
/// `sheet`, and `Back` means the same. `Back`: a `page`, where only that key does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tap { No, #[cfg(feature = "page")] Back, Plain, Beside, Lights }
#[cfg(feature = "page")] pub(crate) const BACK: Tap = Tap::Back;
#[cfg(not(feature = "page"))] pub(crate) const BACK: Tap = Tap::Beside;
impl Tap {
    /// Of a finger.
    pub fn answers(self) -> bool { self != Tap::No && !(PAGES && self == BACK) }
}
#[derive(Clone, Copy, PartialEq, Eq)]
/// A width or a height.
pub enum Len { /** as large as what is in it */ Fit, /** as large as there is room; along a row or a column, all that the others leave, and several share it */ Fill, /** so many units, 160 to an inch */ Dp(i16) }
#[derive(Clone, Copy, PartialEq, Eq)]
/// Where across a row or a column things stand that are not as large as there is room.
pub enum Align { Start, Center, End }
/// Where in a row or a column goes what is left over: `Align`, but along it. Where something grows nothing is left.
#[cfg(feature = "spread")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spread { Start, Center, End, /** the first and the last stand at the edges */ Between, /** each has as much on both of its sides */ Around, /** as much at the edges as between two */ Evenly }
#[cfg(feature = "spread")]
impl Spread {
    /// How much of `free` stands before number `i` of `n`. In parts, so that no pixel is lost and none of the gaps is larger than another by more than one.
    pub(crate) fn before(self, free: i32, i: i32, n: i32) -> i32 {
        let (parts, of) = match self { Spread::Start => (0, 1), Spread::Center => (1, 2), Spread::End => (1, 1), Spread::Between => (i, n - 1), Spread::Around => (2 * i + 1, 2 * n), Spread::Evenly => (i + 1, n + 1) };
        (free * parts).checked_div(of).unwrap_or(0)
    }
}
/// The letters of a text or of a field. `ready`: whoever sees the field is already writing in it.
#[derive(Clone, Copy)]
pub(crate) struct Words { pub bold: bool, pub size: i16, pub line: i16, pub most: i16, pub ready: bool }
impl Words { pub fn face(&self, l: &Look) -> &'static Face { if self.bold { l.bold } else { l.text } } }
pub(crate) enum Shape { Row, Col, Stack, /** and what places it */ Scroll(fn(Nodes, &mut Cx, &mut Slot, &mut Stays, Rect, Rect), Stays), Space, When(Motion), Text(Words), Field(Words, Page), Draw, Part(Box<dyn Part>) }
/// A node is plain numbers. It knows neither the app nor its rows and messages, so every walk over a tree is compiled
/// once: another kind of row costs its own functions and nothing else.
pub(crate) struct Node {
    /// Nodes of this subtree, itself included: the children follow it in the array.
    pub n: usize,
    /// Its place in the tree: the name of what is pressed.
    pub id: u32,
    pub shape: Shape,
    pub w: Len, pub h: Len, pub min_h: i16, pub max_w: i16, pub pad: [i16; 4], pub gap: i16, pub align: Align,
    pub radius: i16, pub ring: i16, /** it has a background */ pub bg: bool, pub tap: Tap, /** other things can be put on it */ pub takes: bool,
    /** what lies below it is seen through it */ pub below: Blur<Box<Frost>>, #[cfg(feature = "spread")] pub spread: Spread,
}
impl Node {
    pub const fn writes(&self) -> bool { matches!(self.shape, Shape::Field(..)) }
    pub fn new(id: u32, shape: Shape) -> Node { let align = if matches!(shape, Shape::Row) { Align::Center } else { Align::Start }; Node { n: 1, id, shape, w: Len::Fill, h: Len::Fit, min_h: 0, max_w: i16::MAX, pad: [0; 4], gap: 0, align, radius: 0, ring: 0, bg: false, tap: Tap::No, takes: false, below: Blur::default(), #[cfg(feature = "spread")] spread: Spread::Start } }
}
/// The other half of a node: what the app says about it.
pub(crate) struct Say<S, K, M> { pub bg: Tint<S, K>, pub sends: Sends<K, M>, /** few have more than that */ pub also: Hands<Box<Also<S, K, M>>>, pub what: What<S, K, M> }
pub(crate) enum Sends<K, M> { Nothing, This(M), With(fn(K) -> M), Write, #[cfg(feature = "along")] Along, #[cfg(feature = "trace")] Trace }
/// For two taps, for a finger that rests, and what else a thing can have.
pub(crate) struct Also<S, K, M> { double: Sends<K, M>, hold: Sends<K, M>, menu: Option<fn(&S, K, &mut Menu<M>)>, carry: Option<Sends<K, M>>, takes: Option<Takes<K, M>>, #[cfg(feature = "along")] along: Option<Box<dyn Fn(K, i32) -> M>>, #[cfg(feature = "trace")] trace: Option<fn(K, Trace) -> M> }
#[derive(Clone, Copy)]
enum Takes<K, M> { On(fn(K, M) -> Option<M>), By(fn(K, M, bool) -> Option<M>) }
/// What is asked of a thing: what it does when it is meant in this way; the rest of one with a menu, of one that is carried,
/// and of one that takes others.
pub(crate) enum Ask<'a, M> { Does(Way, &'a mut Option<Does<M>>), Menu(&'a mut Menu<M>), /** for a field, with this selected: the words of its menu, or what one of them sends */ Words((usize, usize), &'a mut Listed), Word(usize, (usize, usize), &'a mut Option<Does<M>>), Carry(&'a mut Option<M>),
    /** this, on its lower half or not: which side of it that means, and what it sends */ Take(M, bool, &'a mut Option<(Option<bool>, M)>), /** so much of the way */ #[cfg(feature = "along")] Along(i32, &'a mut Option<M>), #[cfg(feature = "trace")] Trace(Trace, &'a mut Option<M>) }
pub(crate) enum What<S, K, M> {
    Nothing,
    When(Get<S, K, bool>),
    Text(fn(&S, K, &mut Out), Tint<S, K>, Option<Get<S, K, bool>>, Option<Box<Field<S, K, M>>>),
    Draw(Box<dyn Drawn<S, K>>),
    List(Box<dyn Rows<S, K, M>>),
}
/// What makes a text a field: how the app takes what is written, what stands there before, and what Enter sends.
pub(crate) struct Field<S, K, M> { pub set: fn(&mut S, String), pub word: fn(&S, Act) -> &'static str, pub hint: fn(&S, K, &mut Out), pub enter: Option<M> }
impl<K, M: Copy> Sends<K, M> {
    fn does(&self, k: K) -> Option<Does<M>> { match *self { Sends::Nothing => None, Sends::This(m) => Some(Does::Send(m)), Sends::With(f) => Some(Does::Send(f(k))), Sends::Write => Some(Does::Write), #[cfg(feature = "along")] Sends::Along => Some(Does::Along), #[cfg(feature = "trace")] Sends::Trace => Some(Does::Trace) } }
}
impl<S, K: Copy, M: Copy> Say<S, K, M> {
    fn new(what: What<S, K, M>) -> Self { Say { bg: Tint::None, sends: Sends::Nothing, also: Hands::default(), what } }
    pub fn asks(&self, s: &S, k: K, a: Ask<M>) {
        if let Ask::Does(Way::Tap, to) = a { *to = self.sends.does(k) } else if let Some(also) = self.also.as_ref() { also.answer(self, s, k, a) }
    }
}
impl<S, K: Copy, M: Copy> Also<S, K, M> {
    const NEW: Self = Also { double: Sends::Nothing, hold: Sends::Nothing, menu: None, carry: None, takes: None, #[cfg(feature = "along")] along: None, #[cfg(feature = "trace")] trace: None };
    fn answer(&self, y: &Say<S, K, M>, s: &S, k: K, a: Ask<M>) {
        match a {
            Ask::Does(Way::Double, to) => *to = self.double.does(k),
            Ask::Does(Way::Hold, to) if self.carry.is_some() => *to = Some(Does::Carry),
            // a finger that rests on a text takes a word, and the menu comes with it
            Ask::Does(_, to) => *to = match (&self.menu, &y.sends) { (None, _) => self.hold.does(k), (_, Sends::Write) => None, _ => Some(Does::Menu) },
            Ask::Menu(to) => if let Some(f) = self.menu { f(s, k, to) },
            Ask::Words(at, to) => if let Some(f) = self.menu { let mut m = Menu::new(at); f(s, k, &mut m); for (s, _) in m.words { to.add((s, true)) } },
            Ask::Word(i, at, to) => if let Some(f) = self.menu { let mut m = Menu::new(at); f(s, k, &mut m); *to = m.says.get(i).map(|m| Does::Send(*m)) },
            Ask::Carry(to) => if let Some(m) = &self.carry && let Some(Does::Send(m)) = m.does(k) { *to = Some(m) },
            Ask::Take(m, low, to) => *to = match self.takes { Some(Takes::On(f)) => f(k, m).map(|m| (None, m)), Some(Takes::By(f)) => f(k, m, low).map(|m| (Some(low), m)), None => None },
            #[cfg(feature = "along")] Ask::Along(at, to) => *to = self.along.as_ref().map(|f| f(k, at)),
            #[cfg(feature = "trace")] Ask::Trace(t, to) => *to = self.trace.map(|f| f(k, t)),
        }
    }
}

/// What the app says of a node in numbers: once a frame, and all three walks go by that. A text and a picture it gives when
/// they are wanted.
#[derive(Clone, Copy, Default)]
pub(crate) struct Told {
    pub bg: Option<Role>, /** its letters */ pub ink: Option<Role>, /** how it lights up, if not like all others */ pub lit: Option<Role>, /** it is there; its letters are struck through */ pub on: bool,
    /** all that its picture depends on */ pub bits: u64, /** what its picture follows */ pub aim: Aim, /** how high that is by itself */ pub high: i32,
    /** the rows of a list, and where it goes */ pub count: u32, pub goes: Option<(u32, u32)>,
}
/// What a walk asks the app about the node `id` of a tree: of the screen, or of one row of a list.
pub(crate) trait Says {
    /// `w`: so wide it is.
    fn tell(&self, id: u32, w: i32) -> Told;
    /// Its letters, or, of a field, what stands there while there are none.
    fn text(&self, id: u32, hint: bool, to: &mut Out);
    /// `now`: how round its corners are, and where it is on the way to what it follows.
    fn paint(&self, _id: u32, _r: Rect, _now: (i32, i32), _c: &mut Canvas) {}
    /// These rows of the list are on the screen from now on: `row` gives them as they are now, whatever the app becomes.
    fn keep(&mut self, _id: u32, _from: u32, _n: u32) {}
    fn row(&mut self, _id: u32, _i: u32, _f: &mut dyn FnMut(&mut dyn Says)) {}
}
/// Whatever these nodes are there for, they are there.
pub(crate) struct Opens<'a> { pub says: &'a mut dyn Says, pub open: Vec<u32> }
impl Says for Opens<'_> {
    fn tell(&self, id: u32, w: i32) -> Told { let t = self.says.tell(id, w); Told { on: t.on || self.open.contains(&id), ..t } }
    fn text(&self, id: u32, hint: bool, to: &mut Out) { self.says.text(id, hint, to) }
    fn row(&mut self, id: u32, i: u32, f: &mut dyn FnMut(&mut dyn Says)) { self.says.row(id, i, f) }
}
pub(crate) struct Asks<'a, S, K, M> { pub s: &'a S, pub k: K, pub says: &'a mut [Say<S, K, M>] }
impl<S, K: Copy, M: Copy> Asks<'_, S, K, M> { fn what(&self, id: u32) -> &What<S, K, M> { self.says.get(id as usize).map_or(&What::Nothing, |s| &s.what) } }
impl<S, K: Copy, M: Copy> Says for Asks<'_, S, K, M> {
    fn tell(&self, id: u32, w: i32) -> Told {
        let (s, k, mut to) = (self.s, self.k, Told::default());
        if let Some(y) = self.says.get(id as usize) {
            to.bg = y.bg.of(s, k);
            match &y.what {
                What::Nothing => {}
                What::When(on) => to.on = on(s, k),
                What::Text(_, ink, struck, _) => (to.ink, to.on) = (ink.of(s, k), struck.is_some_and(|f| f(s, k))),
                What::Draw(d) => d.tell(s, k, w, &mut to),
                What::List(l) => l.tell(s, k, &mut to),
            }
        }
        to
    }
    fn text(&self, id: u32, hint: bool, to: &mut Out) {
        match self.what(id) { What::Text(.., Some(f)) if hint => (f.hint)(self.s, self.k, to), What::Text(get, ..) => get(self.s, self.k, to), #[cfg(feature = "text_with")] What::Draw(d) => d.text(self.s, self.k, to), _ => {} }
    }
    fn paint(&self, id: u32, r: Rect, now: (i32, i32), c: &mut Canvas) { if let What::Draw(d) = self.what(id) { d.paint(self.s, self.k, r, now, c) } }
    fn keep(&mut self, id: u32, from: u32, n: u32) { if let Some(Say { what: What::List(l), .. }) = self.says.get_mut(id as usize) { l.keep(self.s, self.k, from, n) } }
    fn row(&mut self, id: u32, i: u32, f: &mut dyn FnMut(&mut dyn Says)) { if let Some(Say { what: What::List(l), .. }) = self.says.get_mut(id as usize) { l.row(self.s, self.k, i, f) } }
}
/// The rows of a list, whatever they are.
pub(crate) trait Rows<S, K, M> {
    fn tell(&self, s: &S, k: K, to: &mut Told);
    fn to(&mut self, f: Get<S, K, (u32, u32)>);
    fn keep(&mut self, s: &S, k: K, from: u32, n: u32);
    fn row(&mut self, s: &S, k: K, i: u32, f: &mut dyn FnMut(&mut dyn Says));
    fn asks(&self, s: &S, k: K, i: u32, node: u32, a: Ask<M>);
}
struct Of<S, K, R, M> { count: Get<S, K, u32>, goes: Option<Get<S, K, (u32, u32)>>, at: fn(&S, K, u32) -> R, says: Vec<Say<S, R, M>>, from: u32, kept: Vec<R> }
impl<S, K: Copy, R: Copy, M: Copy> Of<S, K, R, M> {
    fn get(&self, s: &S, k: K, i: u32) -> R { self.kept.get(i.wrapping_sub(self.from) as usize).copied().unwrap_or_else(|| (self.at)(s, k, i)) }
}
impl<S, K: Copy, R: Copy, M: Copy> Rows<S, K, M> for Of<S, K, R, M> {
    fn tell(&self, s: &S, k: K, to: &mut Told) { (to.count, to.goes) = ((self.count)(s, k), self.goes.map(|f| f(s, k))) }
    fn to(&mut self, f: Get<S, K, (u32, u32)>) { self.goes = Some(f) }
    fn keep(&mut self, s: &S, k: K, from: u32, n: u32) {
        self.from = from;
        self.kept.clear();
        for i in 0..n { self.kept.add((self.at)(s, k, from + i)); }
    }
    fn row(&mut self, s: &S, k: K, i: u32, f: &mut dyn FnMut(&mut dyn Says)) { let k = self.get(s, k, i); f(&mut Asks { s, k, says: &mut self.says }) }
    fn asks(&self, s: &S, k: K, i: u32, node: u32, a: Ask<M>) { if let Some(y) = self.says.get(node as usize) { y.asks(s, self.get(s, k, i), a) } }
}

/// Builds one level of a screen. `S`: the app, `K`: what a row is (`()` for the screen itself), `M`: the message.
/// Whatever keeps something between two frames (a scroll position, a movement) exists only on the screen itself: rows
/// share their places, so a row that remembers does not compile.
pub struct Build<S: 'static, K: 'static, M: 'static> {
    nodes: Vec<(Node, Slot)>, says: Vec<Say<S, K, M>>,
    /** the one that is being filled; where its length will be it has the one around it */ open: usize,
    /** nobody gets it: there is always one that is open; and there is nothing in it to give back */ spare: ManuallyDrop<(Node, Say<S, K, M>)>,
}
pub(crate) const WORDS: Words = Words { bold: false, size: 16, line: 22, most: 1, ready: false };
/// What only holds others, by a number: so a call carries it.
#[derive(Clone, Copy)] enum Holds { Col, Row, Stack, Space }
/// The node just made; its look and size are set by chaining. `T`: which settings it has.
pub struct Made<'b, S, K, M, T = Any>(&'b mut Node, &'b mut Say<S, K, M>, PhantomData<T>);
/// Of a thing: nothing more is known of it.
pub struct Any;
/// Holds others.
pub struct Many;
/// A text.
pub struct Txt;
/// A text by a function that remembers.
#[cfg(feature = "text_with")]
pub struct Tale;
/// A text the person writes.
pub struct Pen;
/// A list.
pub struct Long;

impl<S: 'static, K: Copy + 'static, M: Copy + 'static> Build<S, K, M> {
    fn new() -> Self { Build { nodes: Vec::new(), says: Vec::new(), open: 0, spare: ManuallyDrop::new((Node::new(0, Shape::Space), Say::new(What::Nothing))) } }
    // A screen is a call for each of its things to begin and one to end, and what these two need no words for is in them: so an app
    // pays twenty bytes for a thing.
    #[inline(never)]
    fn begin(&mut self, shape: Shape, what: What<S, K, M>) {
        let at = self.nodes.len();
        let mut n = Node::new(at as u32, shape);
        n.n = core::mem::replace(&mut self.open, at);
        self.nodes.add((n, Slot::default()));
        self.says.add(Say::new(what));
    }
    #[inline(never)]
    fn hold(&mut self, h: Holds) { self.begin(match h { Holds::Col => Shape::Col, Holds::Row => Shape::Row, Holds::Stack => Shape::Stack, Holds::Space => Shape::Space }, What::Nothing) }
    #[inline(never)]
    fn end<T>(&mut self) -> Made<'_, S, K, M, T> {
        let (at, all) = (self.open, self.nodes.len());
        if let Some((n, _)) = self.nodes.get_mut(at) { self.open = core::mem::replace(&mut n.n, all - at) }
        self.at(at)
    }
    fn at<T>(&mut self, at: usize) -> Made<'_, S, K, M, T> { let (n, y) = &mut *self.spare; Made(self.nodes.get_mut(at).map_or(n, |n| &mut n.0), self.says.get_mut(at).unwrap_or(y), PhantomData) }
    /// What is itself, and holds nothing.
    fn put<T>(&mut self, shape: Shape, what: What<S, K, M>) -> Made<'_, S, K, M, T> { self.begin(shape, what); self.end() }
    fn holds<T>(&mut self, h: Holds, kids: impl FnOnce(&mut Self)) -> Made<'_, S, K, M, T> { self.hold(h); kids(self); self.end() }
    /// One below the other.
    pub fn col(&mut self, kids: impl FnOnce(&mut Self)) -> Made<'_, S, K, M, Many> { self.holds(Holds::Col, kids) }
    /// Side by side, and in further lines what has no room beside the others.
    pub fn row(&mut self, kids: impl FnOnce(&mut Self)) -> Made<'_, S, K, M, Many> { self.holds(Holds::Row, kids) }
    /// Children over each other, the last on top.
    pub fn stack(&mut self, kids: impl FnOnce(&mut Self)) -> Made<'_, S, K, M, Many> { self.holds(Holds::Stack, kids) }
    /// Is there (takes space, is painted, is hit) only while the condition holds; changes at once. As wide as what is in it.
    pub fn when(&mut self, on: Get<S, K, bool>, kids: impl FnOnce(&mut Self)) -> Made<'_, S, K, M> { self.cond(on, Motion::Cut, kids) }
    fn cond(&mut self, on: Get<S, K, bool>, how: Motion, kids: impl FnOnce(&mut Self)) -> Made<'_, S, K, M> {
        self.whether(on, how);
        kids(self);
        self.so()
    }
    #[inline(never)]
    fn whether(&mut self, on: Get<S, K, bool>, how: Motion) { self.begin(Shape::When(how), What::When(on)); self.hold(Holds::Stack) }
    #[inline(never)]
    fn so(&mut self) -> Made<'_, S, K, M> { self.end::<Any>().size(Len::Fit, Len::Fill); self.end().wide(Len::Fit) }
    #[inline(never)]
    /// Nothing, and it takes the room that the others leave: it pushes them apart.
    pub fn space(&mut self) -> Made<'_, S, K, M> { self.holds(Holds::Space, |_| {}).full() }
    /// Nothing, of this size, for a `bg` or a `ring`.
    pub fn boxed(&mut self, w: i16, h: i16) -> Made<'_, S, K, M> { self.space().size(Len::Dp(w), Len::Dp(h)) }
    /// A text that a function writes from the state, on one line as long as `lines` says nothing else.
    pub fn text(&mut self, get: fn(&S, K, &mut Out)) -> Made<'_, S, K, M, Txt> {
        self.words(Shape::Text(WORDS), get, None).size(Len::Fit, Len::Fit)
    }
    fn words<T>(&mut self, shape: Shape, get: fn(&S, K, &mut Out), field: Option<Box<Field<S, K, M>>>) -> Made<'_, S, K, M, T> { self.put(shape, What::Text(get, Tint::Is(Role::Text), None, field)) }
    /// An own picture. `paint` gets the value, never the state: it cannot depend on something the core does not compare.
    pub fn draw<V: Value>(&mut self, w: i16, h: i16, value: Get<S, K, V>, paint: fn(V, Rect, &mut Canvas)) -> Made<'_, S, K, M> {
        self.draw_with(w, h, value, paint)
    }
    /// The same by a function that remembers something: which choice this is, what the least and the most are.
    pub fn draw_with<V: Value>(&mut self, w: i16, h: i16, value: impl Fn(&S, K) -> V + 'static, paint: fn(V, Rect, &mut Canvas)) -> Made<'_, S, K, M> {
        self.put(Shape::Draw, What::Draw(Box::new(Own { value, paint }))).size(Len::Dp(w), Len::Dp(h))
    }
    /// A text by such functions; its colour is said here as well.
    #[cfg(feature = "text_with")]
    pub fn text_with(&mut self, get: impl Fn(&S, K, &mut Out) + 'static, ink: impl Fn(&S, K) -> Role + 'static) -> Made<'_, S, K, M, Tale> {
        self.put(Shape::Text(WORDS), What::Draw(Box::new(Speaks { get, ink }))).size(Len::Fit, Len::Fit)
    }
    /// A picture that turns, once in `every` milliseconds, while it is seen: something goes on, and nobody knows how long.
    /// `paint` gets how much of a turn is done, of 1024; for whoever wants no motion it is always 0.
    pub fn turn(&mut self, w: i16, h: i16, every: u32, paint: fn(i32, Rect, &mut Canvas)) -> Made<'_, S, K, M> { self.flows(w, h, Flows { value: None, every, paint }) }
    fn flows(&mut self, w: i16, h: i16, f: Flows<S, K>) -> Made<'_, S, K, M> { self.put(Shape::Draw, What::Draw(Box::new(f))).size(Len::Dp(w), Len::Dp(h)) }
    /// A picture that the app has, as wide as there is room and as high as it is then; with a size of its own it fills that,
    /// and what is too much is cut off. While there is none, only its place.
    pub fn picture(&mut self, get: for<'a> fn(&'a S, K) -> Option<&'a Drawing>) -> Made<'_, S, K, M> { self.put(Shape::Draw, What::Draw(Box::new(Shown(get)))) }
}
/// What remembers.
impl<S: 'static, M: Copy + PartialEq + 'static> Build<S, (), M> {
    /// As `when`, coming and going through transparency. What leaves is no longer hit.
    pub fn fade(&mut self, on: Get<S, (), bool>, kids: impl FnOnce(&mut Self)) -> Made<'_, S, (), M> { self.cond(on, Motion::Fade, kids) }
    /// As `when`, coming from one side of its place and going back there.
    pub fn slide(&mut self, from: Edge, on: Get<S, (), bool>, kids: impl FnOnce(&mut Self)) -> Made<'_, S, (), M> { self.cond(on, Motion::From(from), kids) }
    /// As `when`, opening downwards: what stands below makes room.
    pub fn unfold(&mut self, on: Get<S, (), bool>, kids: impl FnOnce(&mut Self)) -> Made<'_, S, (), M> { self.cond(on, Motion::Unfold, kids) }
    /// A window over the page, in the middle of it: what has no room in it scrolls. Behind it the page is dark and answers
    /// nothing, and nobody writes there. A tap beside it sends `close`, and so does `Back`. What is set here is the look of the
    /// window itself.
    pub fn sheet(&mut self, on: Get<S, (), bool>, close: M, kids: impl FnOnce(&mut Self)) -> Made<'_, S, (), M, Many> {
        let at = self.over(on, close);
        kids(self);
        self.lies(at)
    }
    // All that such windows have in common is there once, however many the app has.
    fn over(&mut self, on: Get<S, (), bool>, close: M) -> usize {
        self.fade(on, |u| { u.space().full().bg(Role::Scrim).sends(Tap::Beside, Sends::This(close)); });
        self.whether(on, Motion::From(Edge::Bottom));
        self.hold(Holds::Stack);
        self.begin(Shape::Scroll(roll, Stays::default()), What::Nothing);
        self.hold(Holds::Col);
        self.hold(Holds::Col);
        self.open
    }
    fn lies(&mut self, at: usize) -> Made<'_, S, (), M, Many> {
        self.end::<Many>();
        self.end::<Many>().pad(16, 16, 16, 16).align(Align::Center);
        self.end::<Any>().max_w(552);
        self.end::<Many>().full().align(Align::Center);
        self.so();
        self.at(at)
    }
    /// Another page over the whole window, which comes from the right. `Back` sends `close`. What is below answers nothing from
    /// the moment it begins to come, and while it is hidden it is not asked for anything: its pictures stand still and its
    /// sensors sleep.
    #[cfg(feature = "page")]
    pub fn page(&mut self, on: Get<S, (), bool>, close: M, kids: impl FnOnce(&mut Self)) {
        // its place does not move, only what is in it: so it is a wall at once
        self.slide(Edge::Right, on, |u| { u.stack(kids).full().bg(Role::Page); }).set(|n| n.bg = true).sends(Tap::Back, Sends::This(close));
    }
    /// An own picture of one number that goes to where the app has put it, instead of being there at once: a knob, a ring
    /// that fills. `paint` gets where it is now.
    pub fn flow(&mut self, w: i16, h: i16, value: Get<S, (), i32>, paint: fn(i32, Rect, &mut Canvas)) -> Made<'_, S, (), M> { self.flows(w, h, Flows { value: Some(value), every: 0, paint }) }
    /// The same by a function that remembers something.
    pub fn flow_with(&mut self, w: i16, h: i16, value: impl Fn(&S) -> i32 + 'static, paint: fn(i32, Rect, &mut Canvas)) -> Made<'_, S, (), M> {
        self.put(Shape::Draw, What::Draw(Box::new(Goes { value, paint }))).size(Len::Dp(w), Len::Dp(h))
    }
    /// A field to write in. `get` says what is in it, `set` takes what it became: the app keeps the text and may keep it
    /// otherwise than it was written, or not take it. The cursor, the selection, the clipboard and taking back are the
    /// core's. As high as its text, and beyond `lines` it scrolls.
    #[cfg(feature = "write")]
    pub fn write(&mut self, get: fn(&S, (), &mut Out), set: fn(&mut S, String)) -> Made<'_, S, (), M, Pen> where S: crate::Acts {
        self.words(Shape::Field(Words { most: i16::MAX, ..WORDS }, Box::new(crate::pen::Pad::default())), get, Some(Box::new(Field { set, word: S::word, hint: |_, _, _| {}, enter: None }))).sends(Tap::Plain, Sends::Write)
    }
    /// Content of its own height, moved by a finger when there is less room. In a stack it takes no more than it needs.
    pub fn scroll(&mut self, kids: impl FnOnce(&mut Self)) -> Made<'_, S, (), M> { self.begin(Shape::Scroll(roll, Stays::default()), What::Nothing); self.col(kids); self.end() }
    /// Any number of rows; only the visible ones exist. A row is ordinary nodes about `R`.
    pub fn list<R: Copy + 'static>(&mut self, count: Get<S, (), u32>, at: fn(&S, (), u32) -> R, row: fn(&mut Build<S, R, M>)) -> Made<'_, S, (), M, Long> {
        let (nodes, says) = tree(row);
        self.put(Shape::Part(Box::new(List::new(nodes))), What::List(Box::new(Of { count, goes: None, at, says, from: 0, kept: Vec::new() }))).full()
    }
    /// A place to look at closely: two fingers, or `Ctrl` with the wheel, make what is in it up to `most` times larger, one
    /// finger moves it, and two taps bring it nearer and back. A picture, a map, a plan. What is larger than the place can
    /// be made smaller, until all of it is seen.
    #[cfg(feature = "zoom")]
    pub fn zoom(&mut self, most: i16, inside: fn(&mut Build<S, Inside, M>)) -> Made<'_, S, (), M> {
        let (nodes, says) = tree(inside);
        self.put(Shape::Part(Box::new(Zoom::new(nodes, most))), What::List(Box::new(Of { count: |_, _| 1, goes: None, at: |_, _, _| Inside, says, from: 0, kept: Vec::new() }))).full()
    }
}
/// What is in a `zoom` is about this: as with rows, nothing there remembers.
#[derive(Clone, Copy)]
pub struct Inside;
pub(crate) fn tree<S: 'static, K: Copy + 'static, M: Copy + 'static>(f: fn(&mut Build<S, K, M>)) -> (Vec<(Node, Slot)>, Vec<Say<S, K, M>>) {
    let mut b = Build::new();
    b.stack(f).size(Len::Fill, Len::Fit);
    (b.nodes, b.says)
}
impl<S, K, M, T> Made<'_, S, K, M, T> {
    fn set(self, f: impl FnOnce(&mut Node)) -> Self { f(self.0); self }
    fn back(self, t: Tint<S, K>) -> Self { (self.0.bg, self.1.bg) = (true, t); self }
    fn sends(self, t: Tap, m: Sends<K, M>) -> Self { (self.0.tap, self.1.sends) = (t, m); self }
    /// How wide and how high.
    pub fn size(self, w: Len, h: Len) -> Self { self.set(|n| (n.w, n.h) = (w, h)) }
    /// How wide.
    pub fn wide(self, w: Len) -> Self { self.set(|n| n.w = w) }
    /// So many units high.
    pub fn high(self, h: i16) -> Self { self.set(|n| n.h = Len::Dp(h)) }
    /// As wide and as high as there is room: `Len::Fill` both ways. Beside others it takes what they leave.
    pub fn full(self) -> Self { self.size(Len::Fill, Len::Fill) }
    /// At least so high: a finger needs 44.
    pub fn min_h(self, v: i16) -> Self { self.set(|n| n.min_h = v) }
    /// At most so wide.
    pub fn max_w(self, v: i16) -> Self { self.set(|n| n.max_w = v) }
    /// top, right, bottom, left
    pub fn pad(self, t: i16, r: i16, b: i16, l: i16) -> Self { self.set(|n| n.pad = [t, r, b, l]) }
    /// A background without round corners that touches the edge of the safe area goes on under the system bars.
    pub fn bg(self, r: Role) -> Self { self.back(Tint::Is(r)) }
    /// The same, of a colour that depends on the state.
    pub fn bg_by(self, f: Get<S, K, Role>) -> Self { self.back(Tint::By(f)) }
    /// Round corners, for its ground, for its `ring` and for what is pressed.
    pub fn radius(self, v: i16) -> Self { self.set(|n| n.radius = v) }
    /// Only an edge of its colour, so thick, and nothing in it.
    pub fn ring(self, v: i16) -> Self { self.set(|n| n.ring = v) }
    /// Sends `m`. The press and the mouse over it show by themselves.
    pub fn tap(self, m: M) -> Self { self.sends(Tap::Lights, Sends::This(m)) }
    /// The same in a row of a `list`: the message is made of what the row stands for.
    pub fn tap_with(self, f: fn(K) -> M) -> Self { self.sends(Tap::Lights, Sends::With(f)) }
    /// Sends `m` and shows nothing.
    pub fn tap_plain(self, m: M) -> Self { self.sends(Tap::Plain, Sends::This(m)) }
}
#[cfg(any(feature = "hands", feature = "along", feature = "trace"))]
impl<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T> { fn more(self, f: impl FnOnce(&mut Also<S, K, M>)) -> Self { f(self.1.also.get_or_insert_with(|| Box::new(Also::NEW))); self } }
#[cfg(feature = "hands")]
impl<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T> {
    fn also(self, f: impl FnOnce(&mut Also<S, K, M>)) -> Self { if self.0.tap == Tap::No { self.0.tap = Tap::Lights } self.more(f) }
    /// The second of two quick taps sends `m`. The first one sends what `tap` says, at once: nobody waits to learn whether
    /// there will be a second, so the two must go together, like "select" and "open".
    pub fn double(self, m: M) -> Self { self.also(|a| a.double = Sends::This(m)) }
    /// The same in a row of a `list`.
    pub fn double_with(self, f: fn(K) -> M) -> Self { self.also(|a| a.double = Sends::With(f)) }
    /// A finger that rests on it sends `m`, and feels a knock; so does the other button of a mouse. It is no tap then.
    pub fn hold(self, m: M) -> Self { self.also(|a| a.hold = Sends::This(m)) }
    /// The same in a row of a `list`.
    pub fn hold_with(self, f: fn(K) -> M) -> Self { self.also(|a| a.hold = Sends::With(f)) }
}
#[cfg(feature = "along")]
impl<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T> {
    /// It follows a finger that goes sideways, or a mouse, and comes to where it is tapped. `f` says what that sends: at 0 the
    /// finger is where the content begins, at 1024 where it ends. Up and down the finger moves the page, as anywhere.
    pub fn along(self, f: impl Fn(K, i32) -> M + 'static) -> Self { self.more(|a| a.along = Some(Box::new(f))).sends(Tap::Plain, Sends::Along) }
}
/// A finger, a pen or a mouse that draws, one point of its way: `at`, from the left upper corner of the content, whose `size` that is.
#[cfg(feature = "trace")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Trace { pub stage: Stage, pub at: [i16; 2], pub size: [i16; 2], /** when it was there, by the clock of the machine */ pub ms: u32 }
#[cfg(feature = "trace")]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
/// How far a line that a finger draws has come.
pub enum Stage { Begins, Goes, Ends, /** the system took it back, a palm for one: nothing of it was meant */ Lost }
#[cfg(feature = "trace")]
impl<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T> {
    /// It has every point of a finger that goes down on it, at once and wherever that goes: here a finger does not move the page.
    pub fn traces(self, f: fn(K, Trace) -> M) -> Self { self.more(|a| a.trace = Some(f)).sends(Tap::Plain, Sends::Trace) }
}
#[cfg(feature = "carry")]
impl<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T> {
    /// What comes of putting a thing that is carried on it, by the message that says what the thing is; `None`: it does not
    /// take that.
    pub fn takes(self, f: fn(K, M) -> Option<M>) -> Self { self.0.takes = true; self.more(|a| a.takes = Some(Takes::On(f))) }
    /// The same between things, for an order a person makes: the last word says whether it goes after this one or before.
    pub fn sorts(self, f: fn(K, M, bool) -> Option<M>) -> Self { self.0.takes = true; self.more(|a| a.takes = Some(Takes::By(f))) }
    /// It can be taken: by a finger that rests, or by a mouse that pulls. `m` is not sent: it tells the thing it is put on
    /// (`takes`, `sorts`) what this is. Let go where it was, it opens its menu or sends what `hold` says.
    pub fn carry(self, m: M) -> Self { self.also(|a| a.carry = Some(Sends::This(m))) }
    /// The same in a row of a `list`: the message says which row it is.
    pub fn carry_with(self, f: fn(K) -> M) -> Self { self.also(|a| a.carry = Some(Sends::With(f))) }
}
#[cfg(feature = "menu")]
impl<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T> {
    /// A finger that rests on it, or the other button of a mouse, opens a menu. On a field these are more words in the menu
    /// over its text.
    pub fn menu(self, items: fn(&S, K, &mut Menu<M>)) -> Self { self.also(|a| a.menu = Some(items)) }
}
#[cfg(feature = "blur")]
impl<S, M, T> Made<'_, S, (), M, T> {
    /// What lies below is seen through it as through frosted glass: `spread` units from a sharp edge down there it is gone.
    /// The background of such a thing lets something through: `Role::Glass`.
    pub fn blur(self, spread: i16) -> Self { self.set(|n| n.below = Some(Box::new(Frost::new(spread)))) }
}
impl<S, K, M> Made<'_, S, K, M, Many> {
    /// So much between two things, and between two lines of a row.
    pub fn gap(self, v: i16) -> Self { self.set(|n| n.gap = v) }
    /// Across: in a row up and down, in a column to the sides.
    pub fn align(self, a: Align) -> Self { self.set(|n| n.align = a) }
    /// Along: what is left over goes to an edge, between the things, or around each.
    #[cfg(feature = "spread")]
    pub fn spread(self, s: Spread) -> Self { self.set(|n| n.spread = s) }
}
/// Has letters.
pub trait Letters {}
impl Letters for Txt {}
impl Letters for Pen {}
#[cfg(feature = "text_with")]
impl Letters for Tale {}
/// Whose colour is said by chaining.
pub trait Inked: Letters {}
impl Inked for Txt {}
impl Inked for Pen {}
impl<S, K, M> Made<'_, S, K, M, Pen> {
    fn field(self, f: impl FnOnce(&mut Field<S, K, M>)) -> Self { if let What::Text(.., Some(t)) = &mut self.1.what { f(t) } self }
    /// What stands in it while it is empty.
    pub fn hint(self, f: fn(&S, K, &mut Out)) -> Self { self.field(|t| t.hint = f) }
    /// Enter sends `m`; with `Shift` it is a new line, as it is everywhere without this word.
    pub fn enter(self, m: M) -> Self { self.field(|t| t.enter = Some(m)) }
    /// Whoever sees it is already writing in it.
    pub fn ready(self) -> Self { self.txt(|t| t.ready = true) }
}
impl<S, K, M, T: Letters> Made<'_, S, K, M, T> {
    fn txt(self, f: impl FnOnce(&mut Words)) -> Self { if let Shape::Text(t) | Shape::Field(t, _) = &mut self.0.shape { f(t) } self }
    /// How large the letters are, and how far one line is from the next. Without it 16 and 22.
    pub fn font(self, size: i16, line: i16) -> Self { self.txt(|t| (t.size, t.line) = (size, line)) }
    /// By the other face of the look.
    pub fn bold(self) -> Self { self.txt(|t| t.bold = true) }
    /// At most `n` lines, then "…".
    pub fn lines(self, n: i16) -> Self { self.txt(|t| t.most = n) }
}
impl<S, K, M, T: Inked> Made<'_, S, K, M, T> {
    fn colour(self, c: Tint<S, K>) -> Self { if let What::Text(_, ink, ..) = &mut self.1.what { *ink = c } self }
    /// Its colour; without it `Role::Text`.
    pub fn ink(self, r: Role) -> Self { self.colour(Tint::Is(r)) }
    /// A colour that depends on the state.
    pub fn ink_by(self, f: Get<S, K, Role>) -> Self { self.colour(Tint::By(f)) }
}
impl<S, K, M> Made<'_, S, K, M, Long> {
    /// The list goes to a row and shows it first. `f`: a number, and which row that is. Whenever the number is another one than
    /// before (at the beginning 0), it goes there; in between it is the person's to move.
    pub fn goes(self, f: Get<S, K, (u32, u32)>) -> Self { if let What::List(l) = &mut self.1.what { l.to(f) } self }
}
impl<S, K, M> Made<'_, S, K, M, Txt> { /** Struck through while this holds. */ pub fn strike(self, f: Get<S, K, bool>) -> Self { if let What::Text(_, _, s, _) = &mut self.1.what { *s = Some(f) } self } }

pub(crate) trait Drawn<S, K> { /** `w`: so wide it is */ fn tell(&self, s: &S, k: K, w: i32, to: &mut Told); fn paint(&self, _s: &S, _k: K, _r: Rect, _now: (i32, i32), _c: &mut Canvas) {} #[cfg(feature = "text_with")] fn text(&self, _s: &S, _k: K, _to: &mut Out) {} }
/// `every`: it turns, and nobody is asked for a value.
struct Flows<S, K> { value: Option<Get<S, K, i32>>, every: u32, paint: fn(i32, Rect, &mut Canvas) }
impl<S, K> Drawn<S, K> for Flows<S, K> {
    fn tell(&self, s: &S, k: K, _: i32, to: &mut Told) { to.aim = self.value.map_or(Aim::Turns(self.every), |v| Aim::To(v(s, k))) }
    fn paint(&self, _: &S, _: K, r: Rect, now: (i32, i32), c: &mut Canvas) { (self.paint)(now.1, r, c) }
}
#[cfg(feature = "text_with")]
struct Speaks<F, I> { get: F, ink: I }
#[cfg(feature = "text_with")]
impl<S, K, F: Fn(&S, K, &mut Out), I: Fn(&S, K) -> Role> Drawn<S, K> for Speaks<F, I> {
    fn tell(&self, s: &S, k: K, _: i32, to: &mut Told) { to.ink = Some((self.ink)(s, k)) }
    fn text(&self, s: &S, k: K, to: &mut Out) { (self.get)(s, k, to) }
}
struct Goes<F> { value: F, paint: fn(i32, Rect, &mut Canvas) }
impl<S, F: Fn(&S) -> i32> Drawn<S, ()> for Goes<F> {
    fn tell(&self, s: &S, _: (), _: i32, to: &mut Told) { to.aim = Aim::To((self.value)(s)) }
    fn paint(&self, _: &S, _: (), r: Rect, now: (i32, i32), c: &mut Canvas) { (self.paint)(now.1, r, c) }
}
struct Own<F, V> { value: F, paint: fn(V, Rect, &mut Canvas) }
impl<S, K, V: Value, F: Fn(&S, K) -> V> Drawn<S, K> for Own<F, V> {
    fn tell(&self, s: &S, k: K, _: i32, to: &mut Told) { to.bits = (self.value)(s, k).bits() }
    fn paint(&self, s: &S, k: K, r: Rect, _: (i32, i32), c: &mut Canvas) { (self.paint)((self.value)(s, k), r, c) }
}
struct Shown<S, K>(for<'a> fn(&'a S, K) -> Option<&'a Drawing>);
impl<S, K> Drawn<S, K> for Shown<S, K> {
    fn tell(&self, s: &S, k: K, w: i32, to: &mut Told) { if let Some(p) = (self.0)(s, k) { (to.bits, to.high) = (p.id() as u64, ratio(p.h(), w, p.w())) } }
    fn paint(&self, s: &S, k: K, r: Rect, now: (i32, i32), c: &mut Canvas) { if let Some(p) = (self.0)(s, k) { c.picture(p, r, now.0) } }
}
