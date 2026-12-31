//! The border with Java: for the shell, and for every part of the system an app may take (`part!`). What is done by hand is
//! done here, so a part has nothing of it.
use crate::sys::stop;
use alloc::{string::String, vec::Vec};
use carb::Grow;
use core::{ffi::c_void, ptr::null_mut, sync::atomic::{AtomicPtr, Ordering::Relaxed}};

pub type P = *mut c_void;
/// The machine the library was loaded into.
static VM: AtomicPtr<c_void> = AtomicPtr::new(null_mut());
pub(crate) const VERSION: i32 = 0x0001_0006;
/// Java, for as long as one call from there lasts: the first word of every function in `rust` of `part!`.
#[repr(transparent)] pub struct Env(P);
impl Env {
    /// SAFETY: `F` is the type of entry `i` of `JNINativeInterface`.
    unsafe fn at<F: Copy>(&self, i: usize) -> F { unsafe { core::mem::transmute_copy(&*(*(self.0 as *const *const P)).add(i)) } }
    pub(crate) fn raw(&self) -> P { self.0 }
    pub(crate) fn load(vm: P) -> Option<Env> { VM.store(vm, Relaxed); Env::here() }
    /// Of the thread that asks; `None`: Java does not know it.
    #[doc(hidden)]
    #[inline(never)]
    pub fn here() -> Option<Env> {
        let (vm, mut env) = (VM.load(Relaxed), Env(null_mut()));
        if vm.is_null() { return None }
        // SAFETY: entry 6 of a living machine's table is `GetEnv`.
        let get: unsafe extern "system" fn(P, *mut Env, i32) -> i32 = unsafe { core::mem::transmute_copy(&*(*(vm as *const *const P)).add(6)) };
        (unsafe { get(vm, &mut env, VERSION) } == 0).then_some(env)
    }
    /// A text that Java has handed over.
    pub fn string(&self, s: JString) -> String {
        if s.0.is_null() { return String::new() }
        // SAFETY: `GetStringLength` and `GetStringRegion` on a live string, the region being the whole of it.
        let units: Vec<u16> = unsafe {
            let n = self.at::<unsafe extern "system" fn(P, P) -> i32>(164)(self.0, s.0).max(0);
            let mut v: Vec<u16> = carb::gather((0..n).map(|_| 0));
            self.at::<unsafe extern "system" fn(P, P, i32, i32, *mut u16)>(220)(self.0, s.0, 0, n, v.as_mut_ptr());
            v
        };
        carb::utf16(&mut units.into_iter())
    }
    /// A text for Java.
    #[doc(hidden)] pub fn java(&self, s: &str) -> JString {
        let mut units: Vec<u16> = Vec::new();
        for u in s.encode_utf16() { units.add(u); }
        // SAFETY: `NewString` copies `len` units.
        JString(unsafe { self.at::<unsafe extern "system" fn(P, *const u16, i32) -> P>(163)(self.0, units.as_ptr(), units.len() as i32) })
    }
    /// An `int[]` with these.
    #[doc(hidden)] pub fn ints(&self, v: &[u32]) -> JInts {
        // SAFETY: `NewIntArray`, and `SetIntArrayRegion` copies all of `v` into it; without memory there is none.
        unsafe {
            let a = self.at::<unsafe extern "system" fn(P, i32) -> P>(179)(self.0, v.len() as i32);
            if !a.is_null() { self.at::<unsafe extern "system" fn(P, P, i32, i32, *const u32)>(211)(self.0, a, 0, v.len() as i32, v.as_ptr()) }
            JInts(a)
        }
    }
    /// A `byte[]` with these.
    #[doc(hidden)] pub fn bytes(&self, v: &[u8]) -> JBytes {
        // SAFETY: `NewByteArray`, and `SetByteArrayRegion` copies all of `v` into it; without memory there is none.
        unsafe {
            let a = self.at::<unsafe extern "system" fn(P, i32) -> P>(176)(self.0, v.len() as i32);
            if !a.is_null() { self.at::<unsafe extern "system" fn(P, P, i32, i32, *const u8)>(208)(self.0, a, 0, v.len() as i32, v.as_ptr()) }
            JBytes(a)
        }
    }
    /// What is in a `byte[]`.
    pub fn taken(&self, a: JBytes) -> Vec<u8> {
        if a.0.is_null() { return Vec::new() }
        // SAFETY: `GetArrayLength` and `GetByteArrayRegion` on a live one, the region being the whole of it.
        unsafe {
            let n = self.at::<unsafe extern "system" fn(P, P) -> i32>(171)(self.0, a.0).max(0);
            let mut v = carb::bytes(n as usize);
            self.at::<unsafe extern "system" fn(P, P, i32, i32, *mut u8)>(200)(self.0, a.0, 0, v.len() as i32, v.as_mut_ptr());
            v
        }
    }
    /// SAFETY: `n` bytes at `at` are there as long as Java has it, and nobody else uses them meanwhile.
    #[doc(hidden)] pub unsafe fn buffer(&self, at: *mut u8, n: usize) -> JBuffer {
        // SAFETY: `NewDirectByteBuffer`, and what is said above.
        JBuffer(unsafe { self.at::<unsafe extern "system" fn(P, P, i64) -> P>(229)(self.0, at.cast(), n as i64) })
    }
    /// What Java, or the system behind it, has in there; nothing if it lies in the heap of Java, where it may move. For as long
    /// as the call lasts that has brought it.
    pub fn seen<'a>(&'a self, b: &'a JBuffer) -> &'a [u8] {
        if b.0.is_null() { return &[] }
        // SAFETY: `GetDirectBufferAddress` and `GetDirectBufferCapacity` say where it lies and how long it is; the caller of a
        // native method keeps what it hands over.
        unsafe {
            let at = self.at::<unsafe extern "system" fn(P, P) -> *const u8>(230)(self.0, b.0);
            let n = self.at::<unsafe extern "system" fn(P, P) -> i64>(231)(self.0, b.0);
            if at.is_null() || n <= 0 { &[] } else { core::slice::from_raw_parts(at, n as usize) }
        }
    }
    /// A class by its name, NUL at the end.
    // SAFETY: `FindClass` with a constant.
    pub(crate) fn class(&self, name: &'static str) -> P { unsafe { self.at::<unsafe extern "system" fn(P, *const u8) -> P>(6)(self.0, name.as_ptr()) } }
    /// What the class calls in Rust. `false`: there is no such class, or a name or a type differs from the Java side.
    // SAFETY: `RegisterNatives` with what the constants of `natives!` say.
    pub(crate) fn natives(&self, class: P, m: &[Method]) -> bool { !class.is_null() && (m.is_empty() || unsafe { self.at::<unsafe extern "system" fn(P, P, *const Method, i32) -> i32>(215)(self.0, class, m.as_ptr(), m.len() as i32) } == 0) }
}
/// A type both sides know. SAFETY: `SIG` is what Java calls the type.
pub unsafe trait Java { const SIG: &'static str; }
unsafe impl Java for () { const SIG: &'static str = "V"; }
unsafe impl Java for i32 { const SIG: &'static str = "I"; }
unsafe impl Java for i64 { const SIG: &'static str = "J"; }
unsafe impl Java for f32 { const SIG: &'static str = "F"; }
#[repr(transparent)] pub struct JSurface(pub(crate) P);
unsafe impl Java for JSurface { const SIG: &'static str = "Landroid/view/Surface;"; }
/// `String` of Java: `Env::string` reads it.
#[repr(transparent)] pub struct JString(P);
unsafe impl Java for JString { const SIG: &'static str = "Ljava/lang/String;"; }
/// `int[]`.
#[repr(transparent)] pub struct JInts(P);
unsafe impl Java for JInts { const SIG: &'static str = "[I"; }
/// `byte[]`: `Env::taken` reads it.
#[repr(transparent)] pub struct JBytes(P);
unsafe impl Java for JBytes { const SIG: &'static str = "[B"; }
/// A direct `ByteBuffer`, memory that is not of Java, as Java sees it: `Env::seen` looks into it.
#[repr(transparent)] pub struct JBuffer(P);
unsafe impl Java for JBuffer { const SIG: &'static str = "Ljava/nio/ByteBuffer;"; }

/// `(args)result`, NUL at the end; too long does not compile.
pub const fn sig(args: &[&str], result: &str) -> [u8; 96] {
    let (mut out, mut n, mut i) = ([0; 96], 1, 0);
    out[0] = b'(';
    while i < args.len() { let (b, mut j) = (args[i].as_bytes(), 0); while j < b.len() { out[n] = b[j]; (n, j) = (n + 1, j + 1) } i += 1 }
    out[n] = b')';
    let (b, mut j) = (result.as_bytes(), 0);
    while j < b.len() { out[n + 1 + j] = b[j]; j += 1 }
    assert!(n + 1 + j < 96);
    out
}
#[repr(C)] pub struct Method { name: *const u8, sig: *const [u8; 96], f: *const c_void }
impl Method { /** `name` with NUL at its end */ pub const fn new(name: &'static str, sig: &'static [u8; 96], f: *const c_void) -> Method { Method { name: name.as_ptr(), sig, f } } }
pub struct Natives<const N: usize>(pub [Method; N]);
// SAFETY: constants.
unsafe impl<const N: usize> Sync for Natives<N> {}
/// Name, signature and code of every method Java calls, in one place: the signature is made of the Rust types.
#[doc(hidden)]
#[macro_export]
macro_rules! natives { ($TABLE:ident; $($name:ident($env:ident $(, $a:ident: $t:ty)*) -> $r:ty $body:block)*) => {
    static $TABLE: $crate::java::Natives<{ <[&str]>::len(&[$(stringify!($name)),*]) }> = $crate::java::Natives([$($crate::java::Method::new(concat!(stringify!($name), "\0"),
        const { &$crate::java::sig(&[$(<$t as $crate::java::Java>::SIG),*], <$r as $crate::java::Java>::SIG) },
        { extern "system" fn call($env: $crate::java::Env, _: $crate::java::P $(, $a: $t)*) -> $r $body call as *const core::ffi::c_void }
    )),*]);
} }

/// For every part; an app without one has nothing of it.
mod away { crate::part! { "carb/rt/Away"; java { fn news(); } rust {} } }
/// A part has something new, or something has come to an end: the app looks again, once this thread is through with what it does
/// now. From any thread that Java knows, and also from inside a call of the app.
pub fn news() { away::news(); }

/// What Rust hands to Java.
pub trait Give { const SIG: &'static str; fn give(self, e: &Env) -> i64; }
impl Give for i32 { const SIG: &'static str = "I"; fn give(self, _: &Env) -> i64 { self as u32 as i64 } }
impl Give for i64 { const SIG: &'static str = "J"; fn give(self, _: &Env) -> i64 { self } }
impl Give for &str { const SIG: &'static str = "Ljava/lang/String;"; fn give(self, e: &Env) -> i64 { e.java(self).0 as i64 } }
impl Give for &[u8] { const SIG: &'static str = "[B"; fn give(self, e: &Env) -> i64 { e.bytes(self).0 as i64 } }
impl Give for &[u32] { const SIG: &'static str = "[I"; fn give(self, e: &Env) -> i64 { e.ints(self).0 as i64 } }

pub struct Call { name: &'static str, sig: &'static [u8; 96], id: AtomicPtr<c_void> }
impl Call { pub const fn new(name: &'static str, sig: &'static [u8; 96]) -> Call { Call { name, sig, id: AtomicPtr::new(null_mut()) } } }
/// The Java half of a part.
pub struct Class { name: &'static str, calls: &'static [Call], this: AtomicPtr<c_void> }
impl Class {
    pub const fn new(name: &'static str, calls: &'static [Call]) -> Self { Class { name, calls, this: AtomicPtr::new(null_mut()) } }
    /// When the app starts: every name of both halves is found now, or the app does not start.
    pub fn open(&self, natives: &[Method]) {
        let (Some(e), true) = (Env::here(), self.this.load(Relaxed).is_null()) else { return };
        let class = e.class(self.name);
        if !e.natives(class, natives) { stop(c"a part has no Java") }
        // SAFETY: `NewGlobalRef` of a class, `GetStaticMethodID` with constants that end with NUL.
        unsafe {
            self.this.store(e.at::<unsafe extern "system" fn(P, P) -> P>(21)(e.0, class), Relaxed);
            for c in self.calls {
                let id = e.at::<unsafe extern "system" fn(P, P, *const u8, *const [u8; 96]) -> P>(113)(e.0, class, c.name.as_ptr(), c.sig);
                if id.is_null() { stop(c"a part has another Java") }
                c.id.store(id, Relaxed);
            }
        }
        // each has something to say
        away::open()
    }
    /// `args` are what `Call::sig` says: `part!` makes both of the same types.
    pub fn call(&self, e: &Env, i: usize, args: &[i64]) -> i32 { self.calls.get(i).map_or(0, |c| c.call(e, &self.this, args)) }
}
impl Call {
    #[inline(never)]
    fn call(&self, e: &Env, this: &AtomicPtr<c_void>, args: &[i64]) -> i32 {
        let id = self.id.load(Relaxed);
        if id.is_null() { return 0 }
        // SAFETY: `CallStaticIntMethodA` of a method found in this class, with its arguments. An exception ends the process
        // here: nothing else may be asked of Java while there is one.
        unsafe {
            let r = e.at::<unsafe extern "system" fn(P, P, P, *const i64) -> i32>(131)(e.0, this.load(Relaxed), id, args.as_ptr());
            if e.at::<unsafe extern "system" fn(P) -> u8>(228)(e.0) != 0 { e.at::<unsafe extern "system" fn(P)>(16)(e.0); stop(c"an exception in a part") }
            r
        }
    }
}
/// The two halves of a part of the system: what Rust calls in a class of Java, and what that class calls in Rust. `open()`
/// ties them together.
///
/// ```ignore
/// mod java { carb_android::part! { "my/zone/Zone"; java { fn ask(n: i32, s: &str); } rust { is(e, s: carb_android::JString) -> () { … } } } }
/// ```
/// In Java the first are `@Called static int ask(int n, String s)`, the second `static native void is(String s)`. What goes there:
/// `i32`, `i64`, `&str`, `&[u8]`, `&[u32]`; what comes: `i32`, `i64`, `f32`, `JString`, `JBytes`, `JInts`, `JBuffer`.
#[macro_export]
macro_rules! part { ($class:literal; java { $(fn $call:ident($($a:ident: $t:ty),*);)* } rust { $($natives:tt)* }) => {
    $crate::natives! { NATIVES; $($natives)* }
    #[allow(non_camel_case_types)] enum Nth { $($call),* }
    static CLASS: $crate::java::Class = $crate::java::Class::new(concat!($class, "\0"), {
        static CALLS: [$crate::java::Call; [$(stringify!($call)),*].len()] = [$($crate::java::Call::new(concat!(stringify!($call), "\0"), const { &$crate::java::sig(&[$(<$t as $crate::java::Give>::SIG),*], "I") })),*];
        &CALLS
    });
    pub fn open() { CLASS.open(&NATIVES.0) }
    $(pub fn $call($($a: $t),*) -> i32 { $crate::java::Env::here().map_or(0, |e| CLASS.call(&e, Nth::$call as usize, &[$($crate::java::Give::give($a, &e)),*])) })*
} }
