//! The UI core. A screen is ordinary Rust functions run ONCE: they leave a flat tree whose nodes hold plain functions of
//! the app state. On an event the core asks every value again, compares it with what is on the screen and repaints only
//! what differs. The app never says "redraw", never lists what a node depends on and never sees a size.
//!
//! Answers are immediate: whatever is under the finger shows the press in the next frame, without a word from the app.
//! Motion is the exception and is asked for by name (`fade`, `slide`, `unfold`); it never holds an input back.
#![no_std]
#![forbid(unsafe_code)]
// what serves only a thing the app has not named is dead there; with all of them (`examples/polygon`, the laws) nothing may be
#![cfg_attr(not(all(feature = "blur", feature = "carry", feature = "menu", feature = "zoom")), allow(dead_code, unused_imports))]
extern crate alloc;
mod app;
#[doc(hidden)] pub mod art;
mod blur;
mod canvas;
mod edit;
mod grow;
mod layout;
#[doc(hidden)] pub mod letters;
mod list;
mod motion;
mod name;
mod over;
#[cfg(feature = "paper")]
mod paper;
mod past;
mod pen;
#[cfg(feature = "proof")]
pub mod proof;
mod rare;
mod screen;
mod seen;
mod shown;
mod text;
mod touch;
mod tree;
mod ui;
mod zoom;
pub use app::{Acts, App};
// what is hidden where it stands is for the shells: an app has no use for it
pub use app::{Aside, Clip, Job, Keeper, Live, Picture, Place, Window, Writes};
pub use art::Art;
pub use carb_kernels::{Last, Once};
pub use carb_kernels::{bytes, copied, points};
pub use canvas::{Canvas, Drawing, Look, Rect, Role, Theme, whole};
pub use edit::{Act, Hold, Key, letter};
pub use grow::{Grow, fill, gather, one, order, own, put_in, reverse, swap_out, take_out, utf8, utf16};
pub use motion::Edge;
pub use name::named;
pub use over::Menu;
#[cfg(feature = "paper")]
pub use paper::{Paper, Sheet};
pub use past::{Mark, Past};
pub use letters::Font;
pub use text::{Face, Out};
pub use touch::Touch;
#[cfg(feature = "trace")] pub use tree::{Stage, Trace};
pub use tree::{Align, Any, Build, Does, Inked, Inside, Len, Letters, Long, Made, Many, Pen, Txt};
#[cfg(feature = "spread")] pub use tree::Spread;
#[cfg(feature = "text_with")] pub use tree::Tale;
pub use screen::Screen;
pub use shown::look;
#[cfg(feature = "shown")] pub use shown::{May, Shown, Stands};
pub use shown::{DAY, Every, again, is_seen, minute, visit};
pub use shown::{back, clock, seen, works};
pub use ui::{Env, Ui};

/// What a shell has only for an app that writes, or that keeps something: it is there if `Cargo.toml` names it, and in no other.
macro_rules! only { ($d:tt $($name:ident $feature:literal)*) => { $(
    #[cfg(feature = $feature)] #[doc(hidden)] #[macro_export] macro_rules! $name { ($d($d t:tt)*) => { $d($d t)* } }
    #[cfg(not(feature = $feature))] #[doc(hidden)] #[macro_export] macro_rules! $name { ($d($d t:tt)*) => {} }
)* } }
only! { $ writes "write" keeps "keep" }
pub use rare::WRITES;
/// The app hears the letters of a keyboard.
#[doc(hidden)] pub const KEYS: bool = cfg!(feature = "keys");

/// The fonts that the app's `Cargo.toml` names, each a `Face`: the letters it writes and those of `fonts/set.txt` (`carb_bake`).
#[macro_export]
macro_rules! font { () => { include!(concat!(env!("OUT_DIR"), "/font.rs")); } }

/// A value a node shows: comparable by its bits.
pub trait Value: Copy + 'static { /** What it is compared by: equal, and nothing is painted. */ fn bits(self) -> u64; }
macro_rules! values { ($($t:ty)*) => { $(impl Value for $t { fn bits(self) -> u64 { self as u64 } })* } }
values!(bool char u8 u16 u32 u64 i8 i16 i32 i64);
#[cfg(not(feature = "own"))] values!(Role);
#[cfg(feature = "own")] impl Value for Role {
    fn bits(self) -> u64 {
        // its place among the others, and behind that the number
        struct All(u64);
        impl core::hash::Hasher for All { fn finish(&self) -> u64 { self.0 } fn write(&mut self, b: &[u8]) { self.0 = b.iter().rev().fold(0, |a, b| a << 8 | *b as u64) | self.0 << 32 } }
        let mut all = All(0);
        core::hash::Hash::hash(&self, &mut all);
        all.0
    }
}
impl Value for &'static str { fn bits(self) -> u64 { mix_str(0, self) } }
/// It lies where it lies as long as the app lives, and another one lies elsewhere.
impl Value for &'static Art { fn bits(self) -> u64 { core::ptr::from_ref(self) as u64 } }
impl<A: Value> Value for Option<A> { fn bits(self) -> u64 { self.map_or(0, |v| mix(1, v.bits())) } }
impl<A: Value, B: Value> Value for (A, B) { fn bits(self) -> u64 { mix(self.0.bits(), self.1.bits()) } }
impl<A: Value, B: Value, C: Value> Value for (A, B, C) { fn bits(self) -> u64 { (self.0, (self.1, self.2)).bits() } }

#[inline(never)]
const fn mix(h: u64, v: u64) -> u64 { let m = (h ^ v ^ 0x9e37_79b9_7f4a_7c15) as u128 * 0xd6e8_feb8_6659_fd93; (m as u64) ^ (m >> 64) as u64 }
fn mix_str(h: u64, s: &str) -> u64 {
    let (w, tail) = s.as_bytes().as_chunks::<8>();
    let mut last = [0u8; 8];
    last.iter_mut().zip(tail).for_each(|(a, b)| *a = *b);
    mix(mix(w.iter().fold(h, |h, w| mix(h, u64::from_le_bytes(*w))), u64::from_le_bytes(last)), s.len() as u64)
}

/// The half of a part of the system that is made for this one: `carb::sys!(android web)` is `mod sys`, out of `android.rs` or `web.rs`
/// beside it, and out of `none.rs` everywhere else. So whoever adds a system adds its file and its name.
#[macro_export]
macro_rules! sys {
    (@ [$($known:meta),*]) => { #[cfg(not(any($($known),*)))] #[path = "none.rs"] mod sys; };
    (@ [$($known:meta),*] android $($more:ident)*) => { #[cfg(target_os = "android")] #[path = "android.rs"] mod sys; $crate::sys!(@ [$($known,)* target_os = "android"] $($more)*); };
    (@ [$($known:meta),*] web $($more:ident)*) => { #[cfg(target_arch = "wasm32")] #[path = "web.rs"] mod sys; $crate::sys!(@ [$($known,)* target_arch = "wasm32"] $($more)*); };
    (@ [$($known:meta),*] windows $($more:ident)*) => { #[cfg(windows)] #[path = "windows.rs"] mod sys; $crate::sys!(@ [$($known,)* windows] $($more)*); };
    (@ [$($known:meta),*] linux $($more:ident)*) => { #[cfg(target_os = "linux")] #[path = "linux.rs"] mod sys; $crate::sys!(@ [$($known,)* target_os = "linux"] $($more)*); };
    ($($of:ident)+) => { $crate::sys!(@ [] $($of)+); };
}
