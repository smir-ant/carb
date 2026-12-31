//! Apps in plain Rust: one source, and out of it Android, the web, Windows and Linux.
//!
//! The words of a screen are here as they are; a part, once the app has named it among the `features` of `carb`, is a module: `camera` is
//! `carb::camera`. `cargo carb help` tells of all of them, and begins a project.
#![no_std]
#![forbid(unsafe_code)]
#[doc(inline)] pub use carb_core::*;
#[doc(inline)] pub use carb_shell::*;

#[cfg(feature = "about")] #[doc(inline)] pub use carb_about as about;
#[cfg(feature = "awake")] #[doc(inline)] pub use carb_awake as awake;
#[cfg(feature = "bright")] #[doc(inline)] pub use carb_bright as bright;
#[cfg(feature = "buzz")] #[doc(inline)] pub use carb_buzz as buzz;
#[cfg(feature = "calendar")] #[doc(inline)] pub use carb_calendar as calendar;
#[cfg(feature = "camera")] #[doc(inline)] pub use carb_camera as camera;
#[cfg(feature = "code")] #[doc(inline)] pub use carb_code as code;
#[cfg(feature = "corner")] #[doc(inline)] pub use carb_corner as corner;
#[cfg(feature = "files")] #[doc(inline)] pub use carb_files as files;
#[cfg(feature = "form")] #[doc(inline)] pub use carb_form as form;
#[cfg(feature = "full")] #[doc(inline)] pub use carb_full as full;
#[cfg(feature = "image")] #[doc(inline)] pub use carb_image as image;
#[cfg(feature = "ink")] #[doc(inline)] pub use carb_ink as ink;
#[cfg(feature = "link")] #[doc(inline)] pub use carb_link as link;
#[cfg(feature = "lock")] #[doc(inline)] pub use carb_lock as lock;
#[cfg(feature = "login")] #[doc(inline)] pub use carb_login as login;
#[cfg(feature = "mic")] #[doc(inline)] pub use carb_mic as mic;
#[cfg(feature = "nfc")] #[doc(inline)] pub use carb_nfc as nfc;
#[cfg(feature = "notice")] #[doc(inline)] pub use carb_notice as notice;
#[cfg(feature = "pad")] #[doc(inline)] pub use carb_pad as pad;
#[cfg(feature = "people")] #[doc(inline)] pub use carb_people as people;
#[cfg(feature = "place")] #[doc(inline)] pub use carb_place as place;
#[cfg(feature = "play")] #[doc(inline)] pub use carb_play as play;
#[cfg(feature = "print")] #[doc(inline)] pub use carb_print as print;
#[cfg(feature = "secret")] #[doc(inline)] pub use carb_secret as secret;
#[cfg(feature = "sense")] #[doc(inline)] pub use carb_sense as sense;
#[cfg(feature = "share")] #[doc(inline)] pub use carb_share as share;
#[cfg(feature = "shortcut")] #[doc(inline)] pub use carb_shortcut as shortcut;
#[cfg(feature = "sound")] #[doc(inline)] pub use carb_sound as sound;
#[cfg(feature = "steps")] #[doc(inline)] pub use carb_steps as steps;
#[cfg(feature = "store")] #[doc(inline)] pub use carb_store as store;
#[cfg(feature = "tile")] #[doc(inline)] pub use carb_tile as tile;
#[cfg(feature = "torch")] #[doc(inline)] pub use carb_torch as torch;
#[cfg(feature = "tray")] #[doc(inline)] pub use carb_tray as tray;
#[cfg(feature = "turn")] #[doc(inline)] pub use carb_turn as turn;
#[cfg(feature = "veil")] #[doc(inline)] pub use carb_veil as veil;
#[cfg(feature = "widget")] #[doc(inline)] pub use carb_widget as widget;
#[cfg(feature = "words")] #[doc(inline)] pub use carb_words as words;
