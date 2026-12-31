//! Objects of the system (WinRT), for the parts an app may take. What is done by hand is done here, so a part has nothing of
//! it: it says what an object is (`objects!`) and calls it.
#![allow(unsafe_code)]
use crate::{disk::Path, sys::{Hwnd, P}};
use alloc::{boxed::Box, string::String, vec::Vec};
#[cfg(feature = "may")] use carb::May;
use carb::gather;
use core::{mem::{ManuallyDrop, transmute_copy}, ptr::null_mut, sync::atomic::{AtomicBool, Ordering::SeqCst}};

/// What the system has made for whoever asked. SAFETY: nobody reads it any more.
pub unsafe fn free(p: P) { unsafe { CoTaskMemFree(p) } }
// an argument is a register or a place of eight bytes on the stack, whatever it is
const _: () = assert!(size_of::<P>() == 8);
#[repr(C)] #[derive(Clone, Copy, PartialEq, Eq)] pub struct Id(pub u32, pub u16, pub u16, pub [u8; 8]);
#[link(name = "combase", kind = "raw-dylib")] unsafe extern "system" {
    safe fn RoInitialize(kind: i32) -> i32;
    fn RoGetActivationFactory(name: P, id: *const Id, out: *mut P) -> i32;
    fn RoActivateInstance(name: P, out: *mut P) -> i32;
    fn WindowsCreateString(s: *const u16, n: u32, out: *mut P) -> i32;
    fn WindowsDeleteString(s: P) -> i32;
    fn WindowsGetStringRawBuffer(s: P, n: *mut u32) -> *const u16;
    fn CoCreateInstance(class: *const Id, outer: P, place: u32, id: *const Id, out: *mut P) -> i32;
    fn CoTaskMemFree(p: P);
    safe fn RoUninitialize();
    fn CoIncrementMTAUsage(for_good: *mut P) -> i32;
}
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
    fn CreateThread(who: P, stack: usize, f: unsafe extern "system" fn(P) -> u32, with: P, how: u32, id: *mut u32) -> P;
    fn CloseHandle(h: P) -> i32;
}
/// Before the first object of a thread; more than once does no harm.
pub fn begin() { RoInitialize(0); }
/// From now on every thread may use objects, also one that is not ours.
pub fn pool() { static IS: AtomicBool = AtomicBool::new(false); first(&IS, || { unsafe { CoIncrementMTAUsage(&mut null_mut()) }; }) }
/// Two threads may both be the first and do it twice; but nobody goes on before it is done.
fn first(is: &AtomicBool, f: impl FnOnce()) { if !is.load(SeqCst) { f(); is.store(true, SeqCst) } }
#[test]
fn nobody_goes_on_before_it_is_done() {
    static IS: AtomicBool = AtomicBool::new(false);
    static DONE: AtomicBool = AtomicBool::new(false);
    let wait = || std::thread::sleep(std::time::Duration::from_millis(100));
    let (says, hears) = std::sync::mpsc::channel();
    let one = std::thread::spawn(move || first(&IS, || { says.send(()).unwrap(); wait(); DONE.store(true, SeqCst) }));
    hears.recv().unwrap();
    first(&IS, || { wait(); wait(); });
    assert!(DONE.load(SeqCst), "a thread goes on though what it needs is not there yet");
    one.join().unwrap();
}
/// On a thread of its own, where objects live that ask for the window or for other programs; where there is none, here and now.
pub fn aside(f: Box<dyn FnOnce() + Send>) {
    let f = move || { begin(); f(); RoUninitialize() };
    if let Err(f) = start(f) { f() }
}
/// On a thread of its own, which may use objects. `false`: the system has none for us, and nothing is done.
pub fn thread(f: impl FnOnce() + Send + 'static) -> bool { pool(); start(f).is_ok() }
fn start<F: FnOnce() + Send + 'static>(f: F) -> Result<(), F> {
    unsafe extern "system" fn run<F: FnOnce()>(p: P) -> u32 { /* SAFETY: made below, for this thread alone. */ (unsafe { Box::from_raw(p.cast::<F>()) })(); 0 }
    let p = Box::into_raw(Box::new(f));
    // SAFETY: the box is the thread's, which goes on without its handle; if there is none, it is ours again.
    unsafe { let t = CreateThread(null_mut(), 0, run::<F>, p.cast(), 0, null_mut()); if t.is_null() { return Err(*Box::from_raw(p)) } CloseHandle(t) };
    Ok(())
}

/// One reference to an object that is there; let go of when dropped.
pub struct Obj(P);
impl Drop for Obj { fn drop(&mut self) { /* SAFETY: `Release`, once for each reference. */ unsafe { self.at::<unsafe extern "system" fn(P) -> u32>(2)(self.0) }; } }
impl Obj {
    /// SAFETY: `F` is the type of entry `i` of this object's table.
    #[doc(hidden)] pub unsafe fn at<F: Copy>(&self, i: usize) -> F { unsafe { transmute_copy(&*(*(self.0 as *const *const P)).add(i)) } }
    #[doc(hidden)] pub fn raw(&self) -> P { self.0 }
    /// SAFETY: a reference that is ours now, or null: a call may be all right and still bring nothing. That is never an `Obj`, not
    /// even for a moment: to drop it is to call it.
    unsafe fn take(p: P) -> Option<Obj> { if p.is_null() { None } else { Some(Obj(p)) } }
}
#[test] fn a_call_may_bring_nothing() {
    // SAFETY: null is no reference.
    assert!(unsafe { Obj::take(null_mut()) }.map(core::mem::forget).is_none())
}
pub trait Object: Sized { const ID: Id; fn of(o: Obj) -> Self; fn obj(&self) -> &Obj; }
/// The same object by another of its names.
pub fn to<T: Object>(o: &impl Object) -> Option<T> {
    let (o, mut out) = (o.obj(), null_mut());
    // SAFETY: `QueryInterface`; what it gives is a `T`, for that is the name it was asked for by.
    unsafe { (o.at::<unsafe extern "system" fn(P, *const Id, *mut P) -> i32>(0)(o.0, &T::ID, &mut out) >= 0).then(|| Obj::take(out)).flatten().map(T::of) }
}
/// What makes the objects of a class. `None`: this Windows has no such class.
pub fn factory<T: Object>(class: &str) -> Option<T> {
    let (name, mut out) = (Text::new(class), null_mut());
    // SAFETY: as above.
    unsafe { (RoGetActivationFactory(name.0, &T::ID, &mut out) >= 0).then(|| Obj::take(out)).flatten().map(T::of) }
}
/// An object of what is older than all this: its class is a number.
pub fn create<T: Object>(class: &Id) -> Option<T> {
    let mut out = null_mut();
    // SAFETY: as above.
    unsafe { (CoCreateInstance(class, null_mut(), 1, &T::ID, &mut out) >= 0).then(|| Obj::take(out)).flatten().map(T::of) }
}
/// An empty object of a class.
pub fn make<T: Object>(class: &str) -> Option<T> {
    let (name, mut out) = (Text::new(class), null_mut());
    // SAFETY: as above.
    to(&Any(unsafe { (RoActivateInstance(name.0, &mut out) >= 0).then(|| Obj::take(out)).flatten()? }))
}
/// A string of the system. Null is the empty one.
pub struct Text(P);
impl Drop for Text { fn drop(&mut self) { unsafe { WindowsDeleteString(self.0) }; } }
impl Text {
    pub fn new(s: &str) -> Text {
        let (u, mut out): (Vec<u16>, P) = (gather(s.encode_utf16()), null_mut());
        // SAFETY: it copies so many units.
        unsafe { WindowsCreateString(u.as_ptr(), u.len() as u32, &mut out) };
        Text(out)
    }
    pub fn string(&self) -> String {
        let mut n = 0;
        // SAFETY: the units of a living string, as many as it says.
        let u = unsafe { let p = WindowsGetStringRawBuffer(self.0, &mut n); core::slice::from_raw_parts(p, n as usize) };
        carb::utf16(&mut u.iter().copied())
    }
}
/// What is handed over, and what comes back. SAFETY: `Raw` is what the system has in its place.
pub unsafe trait Put { type Raw; fn put(self) -> Self::Raw; }
unsafe impl Put for u32 { type Raw = u32; fn put(self) -> u32 { self } }
unsafe impl Put for i64 { type Raw = i64; fn put(self) -> i64 { self } }
unsafe impl Put for &Text { type Raw = P; fn put(self) -> P { self.0 } }
unsafe impl Put for &Path { type Raw = *const u16; fn put(self) -> *const u16 { self.at() } }
unsafe impl Put for Option<&Path> { type Raw = *const u16; fn put(self) -> *const u16 { self.map_or(core::ptr::null(), Path::at) } }
unsafe impl Put for Hwnd { type Raw = Hwnd; fn put(self) -> Hwnd { self } }
unsafe impl Put for &'static Id { type Raw = *const Id; fn put(self) -> *const Id { self } }
unsafe impl Put for &'static Answer { type Raw = *const Answer; fn put(self) -> *const Answer { self } }
unsafe impl<T: Object> Put for &'static Event<T> { type Raw = *const Event<T>; fn put(self) -> *const Event<T> { self } }
unsafe impl<T: Object> Put for &T { type Raw = P; fn put(self) -> P { self.obj().0 } }
/// A place in memory for the system to write to, or to read from.
pub struct At<T>(pub *mut T);
// SAFETY: a pointer is what the system has in its place.
unsafe impl<T> Put for At<T> { type Raw = *mut T; fn put(self) -> *mut T { self.0 } }
pub unsafe trait Got: Sized { type Raw: Copy; const NONE: Self::Raw; unsafe fn got(r: Self::Raw) -> Option<Self>; }
unsafe impl Got for u32 { type Raw = u32; const NONE: u32 = 0; unsafe fn got(r: u32) -> Option<u32> { Some(r) } }
unsafe impl Got for i64 { type Raw = i64; const NONE: i64 = 0; unsafe fn got(r: i64) -> Option<i64> { Some(r) } }
unsafe impl Got for f64 { type Raw = f64; const NONE: f64 = 0.0; unsafe fn got(r: f64) -> Option<f64> { Some(r) } }
unsafe impl Got for Text { type Raw = P; const NONE: P = null_mut(); unsafe fn got(r: P) -> Option<Text> { Some(Text(r)) } }
// a string with its end, which is ours to let go of
unsafe impl Got for Path { type Raw = *const u16; const NONE: *const u16 = core::ptr::null(); unsafe fn got(p: *const u16) -> Option<Path> { unsafe { let s = (!p.is_null()).then(|| Path::copy(p)); free(p.cast_mut().cast()); s } } }
unsafe impl<T: Object> Got for T { type Raw = P; const NONE: P = null_mut(); unsafe fn got(r: P) -> Option<T> { unsafe { Obj::take(r) }.map(T::of) } }

crate::objects! {
    // how far something is that takes its time
    Stream(0x905a0fe1, 0xbc53, 0x11df, [0x8c, 0x49, 0x00, 0x1e, 0x4f, 0xc6, 0x86, 0xda]) {}
    Way(0x0000_0036, 0, 0, [0xc0, 0, 0, 0, 0, 0, 0, 0x46]) { 7 stands() -> u32; }
    Rights(0x7c353e2a, 0x46ee, 0x44e5, [0xaf, 0x3d, 0x6a, 0xd3, 0xfc, 0x49, 0xbd, 0x22]) { 8 of(what: &Text) -> Right; }
    Right(0x4c49d915, 0x8a2a, 0x4295, [0x94, 0x37, 0x2d, 0xf7, 0xc3, 0x96, 0xaf, 0xf4]) { 9 is() -> u32; }
}
/// Windows asks nobody about a program like this one: the person has a switch for all of them, one for each thing. 0 and 2: it is
/// off, 3 the person would be asked, 4 it is on. It asks nobody. `None`: an old Windows does not have it.
pub fn right(what: &str) -> Option<u32> { factory::<Rights>("Windows.Security.Authorization.AppCapabilityAccess.AppCapability")?.of(&Text::new(what))?.is() }
/// How the switch for this thing stands now, where nobody asks: what the app knows better stays.
#[cfg(feature = "may")] pub fn stands(may: &May, what: &str) {
    let was = may.last();
    if was != May::CANNOT { may.is(if matches!(right(what), Some(0 | 2)) { May::NO } else if was > May::CANNOT { was } else { May::YES }) }
}
/// The person wants it: it is allowed, or here is the switch.
#[cfg(feature = "may")] pub fn wanted(may: &May, what: &str) { if may.last() == May::NO { crate::visit(carb::one(&["ms-settings:privacy-", what])) } else if crate::on_a_screen() { may.is(May::YES) } }
/// An object that has no other name than that it is one.
pub struct Any(Obj);
impl Object for Any { const ID: Id = Id(0, 0, 0, OLD); fn of(o: Obj) -> Any { Any(o) } fn obj(&self) -> &Obj { &self.0 } }
/// A file in memory, as the objects of the system read one. They have a copy of it.
pub fn stream(b: &[u8]) -> Option<Stream> {
    // SAFETY: each function is of the type it is called by, and what comes back is of the name that was asked for.
    unsafe {
        let made: unsafe extern "system" fn(*const u8, u32) -> P = core::mem::transmute(crate::find("shlwapi.dll", c"SHCreateMemStream")?);
        let s = Any::got(made(b.as_ptr(), b.len() as u32))?;
        let over: unsafe extern "system" fn(P, u32, *const Id, *mut P) -> i32 = core::mem::transmute(crate::find("shcore.dll", c"CreateRandomAccessStreamOverStream")?);
        let mut p = null_mut();
        over(s.0.0, 0, &Stream::ID, &mut p);
        Stream::got(p)
    }
}
/// The processor of the pictures, or in its place the one that has no window: `ID3D11Device`, and what it is told its work by.
pub fn graphics<D: Object, C: Object>() -> Option<(D, C)> {
    // SAFETY: as above.
    unsafe {
        let first: unsafe extern "system" fn(P, u32, P, u32, P, u32, u32, *mut P, P, *mut P) -> i32 = core::mem::transmute(crate::find("d3d11.dll", c"D3D11CreateDevice")?);
        [1, 5].iter().find_map(|kind| { let (mut d, mut c) = (null_mut(), null_mut()); first(null_mut(), *kind, null_mut(), 0x20, null_mut(), 0, 7, &mut d, null_mut(), &mut c); Some((D::got(d)?, C::got(c)?)) })
    }
}
/// Waits, away from the window, for an operation that takes its time: ten seconds at the most. `None`: nothing has come of it.
pub fn over<T: Object>(what: T) -> Option<T> {
    let way = to::<Way>(&what)?;
    let from = crate::now();
    while crate::now().wrapping_sub(from) < 10_000 { match way.stands()? { 0 => crate::sys::pause(2), 1 => return Some(what), _ => return None } }
    None
}
/// Names, places in the table and types, as the metadata of the system has them. `None` from any call: it has failed.
#[doc(hidden)]
#[macro_export]
macro_rules! objects {
    ($($I:ident($a:literal, $b:literal, $c:literal, $d:expr) { $($slot:literal $f:ident($($x:ident: $t:ty),*) $(-> $r:ty)?;)* })*) => { $(
        pub struct $I($crate::rt::Obj);
        impl $crate::rt::Object for $I { const ID: $crate::rt::Id = $crate::rt::Id($a, $b, $c, $d); fn of(o: $crate::rt::Obj) -> $I { $I(o) } fn obj(&self) -> &$crate::rt::Obj { &self.0 } }
        #[allow(dead_code, clippy::macro_metavars_in_unsafe, reason = "what comes in is names, types and numbers, never code")] impl $I { $($crate::objects! { @ $slot $f($($x: $t),*) $(-> $r)? })* }
    )* };
    (@ $slot:literal $f:ident($($x:ident: $t:ty),*)) => {
        // SAFETY: the entry is of this type: `objects!` was told so.
        pub fn $f(&self, $($x: $t),*) -> Option<()> { unsafe { self.0.at::<unsafe extern "system" fn($crate::rt::Ptr $(, <$t as $crate::rt::Put>::Raw)*) -> i32>($slot)(self.0.raw() $(, $crate::rt::Put::put($x))*) >= 0 }.then_some(()) }
    };
    (@ $slot:literal $f:ident($($x:ident: $t:ty),*) -> $r:ty) => {
        pub fn $f(&self, $($x: $t),*) -> Option<$r> {
            let mut out = <$r as $crate::rt::Got>::NONE;
            // SAFETY: as above; what comes back is of the type that was asked for.
            unsafe { if self.0.at::<unsafe extern "system" fn($crate::rt::Ptr $(, <$t as $crate::rt::Put>::Raw)*, *mut <$r as $crate::rt::Got>::Raw) -> i32>($slot)(self.0.raw() $(, $crate::rt::Put::put($x))*, &mut out) < 0 { return None } <$r as $crate::rt::Got>::got(out) }
        }
    };
}
pub type Ptr = P;

/// Who hears what an operation has come to: a number, -1 if it has failed. It comes on another thread.
#[repr(C)] pub struct Answer { table: &'static Table, id: Id, f: fn(i32) }
#[repr(C)] struct Table { ask: unsafe extern "system" fn(P, *const Id, *mut P) -> i32, hold: extern "system" fn(P) -> u32, drop: extern "system" fn(P) -> u32, call: unsafe extern "system" fn(P, P, P) -> i32 }
static TABLE: Table = Table { ask, hold, drop: hold, call };
/// For an object of our own that is a constant: nobody counts it.
pub extern "system" fn hold(_: P) -> u32 { 1 }
/// Its answer when it is asked for another of its names. SAFETY: `out` is a place for that.
pub unsafe fn named(it: Option<P>, out: *mut P) -> i32 { unsafe { *out = it.unwrap_or(null_mut()) }; if it.is_some() { 0 } else { 0x8000_4002u32 as i32 } }
/// How the names end that are older than all others.
pub const OLD: [u8; 8] = [0xc0, 0, 0, 0, 0, 0, 0, 0x46];
/// The name of what may be called on any thread.
pub const FREE: Id = Id(0x94ea_2b94, 0xe9cc, 0x49e0, [0xc0, 0xff, 0xee, 0x64, 0xca, 0x8f, 0x5b, 0x90]);
/// An object that is only lent to us, for as long as the call lasts: it is not let go of. SAFETY: it is one of that kind, or none.
pub unsafe fn lent<T: Object>(p: P) -> Option<ManuallyDrop<T>> { unsafe { Obj::take(p) }.map(|o| ManuallyDrop::new(T::of(o))) }
unsafe extern "system" fn ask(this: P, id: *const Id, out: *mut P) -> i32 {
    // SAFETY: the system hands an object of this table, a name and a place for the answer.
    unsafe { named((*id == Any::ID || *id == FREE || *id == (*(this as *const Answer)).id).then_some(this), out) }
}
unsafe extern "system" fn call(this: P, op: P, how: P) -> i32 {
    let mut n = -1;
    // SAFETY: `GetResults` of the operation that is over, whose result is a number: such are the names in `Answer::new`.
    unsafe {
        if how as usize as i32 == 1 { let get: unsafe extern "system" fn(P, *mut i32) -> i32 = transmute_copy(&*(*(op as *const *const P)).add(8)); if get(op, &mut n) < 0 { n = -1 } }
        ((*(this as *const Answer)).f)(n);
    }
    0
}
impl Answer { /** `id`: of the handler for operations that end with a number */ pub const fn new(id: Id, f: fn(i32)) -> Answer { Answer { table: &TABLE, id, f } } }
/// Who hears of something each time it happens, with what has come of it, or whom it has happened to if nothing comes with it. On another
/// thread. It begins as `Answer` does.
#[repr(C)] pub struct Event<T: 'static> { table: &'static Table, id: Id, f: fn(&T) }
unsafe extern "system" fn came<T: Object + 'static>(this: P, from: P, what: P) -> i32 {
    // SAFETY: the system lends an object of the kind `id` names, for as long as this call lasts; it may be none.
    unsafe { if let Some(o) = lent(if what.is_null() { from } else { what }) { ((*(this as *const Event<T>)).f)(&o) } }
    0
}
impl<T: Object + 'static> Event<T> { /** `id`: of the handler for events with a `T` */ pub const fn new(id: Id, f: fn(&T)) -> Event<T> { Event { table: const { &Table { ask, hold, drop: hold, call: came::<T> } }, id, f } } }
