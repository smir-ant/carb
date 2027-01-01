//! The Android shell. `Main.java` hands every callback of the system over in one call; `shell` decides (no unsafe there);
//! `sys` is all that touches the system, and `carb-posix` its disk. The picture is painted by the processor and copied into the window's buffer.
//!
//! What a part takes from here is told; all else is for the shell, and may change.
#![no_std]
#![cfg(target_os = "android")]
extern crate alloc;
use carb_posix as disk;
#[doc(hidden)]
pub mod java;
mod shell;
#[doc(hidden)]
pub mod sys;
pub use java::{Env, JBuffer, JBytes, JInts, JString, news};
#[doc(hidden)] pub use sys::news_now;

/// The one line of an app: `main!(start)`, where `start` makes the app: see `carb::store::Start`.
#[macro_export]
macro_rules! main { ($start:path) => {
    #[unsafe(no_mangle)]
    extern "system" fn JNI_OnLoad(vm: $crate::sys::Vm, _: *mut core::ffi::c_void) -> i32 { vm.load(|| $crate::sys::window($start), $crate::sys::saver(&$start)) }
} }
