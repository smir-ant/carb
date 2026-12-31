//! One line in an app, on every system: `carb::main!(start)`. The compiler picks the shell; an app names none.
//! Where a program is a file of its own, its `main.rs` has one more: `carb::program!(app::run)`.
#![no_std]
#[cfg(target_os = "android")] pub use carb_android::main;
#[cfg(target_arch = "wasm32")] pub use carb_web::main;
#[cfg(target_os = "none")] pub use carb_proof::main;
#[cfg(target_os = "linux")] pub use carb_linux::{main, program};
#[cfg(windows)] pub use carb_windows::{main, program};
