//! What an app has only if it says so: `features` of `carb` in its `Cargo.toml`. In any other nothing is left of it, not even
//! its place: where it could be there is a `None` for good, and all that would be done with it goes away by itself.
#[allow(unused_imports, reason = "for `unnamed`: who has named all of it needs none")]
use {crate::{Build, Made, Many, Menu, Out, Pen, Role}, alloc::string::String};
use core::marker::PhantomData;
#[cfg(not(feature = "write"))] use crate::{Canvas, Rect, layout::{Cx, Keep, View}, over::Board, pen::{Heard, Said}, tree::Words};

/// Such a `None`, with those words of an `Option` that are used here. Who has named all of it needs none.
#[allow(dead_code)]
pub(crate) struct Nil<T>(PhantomData<T>);
impl<T> Default for Nil<T> { fn default() -> Self { Nil(PhantomData) } }
#[allow(dead_code)]
impl<T> Nil<T> {
    pub fn is_some(&self) -> bool { false }
    pub fn as_ref(&self) -> Option<&T> { None }
    pub fn as_mut(&mut self) -> Option<&mut T> { None }
    pub fn take(&mut self) -> Option<T> { None }
    pub fn replace(&mut self, _: T) -> Option<T> { None }
}
/// What a field is, and whether there is any: with none its place cannot be made, and all that is done with it goes away.
#[cfg(feature = "write")] pub(crate) type Page = alloc::boxed::Box<dyn crate::pen::Write>;
#[cfg(not(feature = "write"))] pub(crate) enum Page {}
/// The app has fields to write in.
#[doc(hidden)] pub const WRITES: bool = cfg!(feature = "write");
pub(crate) const PAGES: bool = cfg!(feature = "page");
#[cfg(not(feature = "write"))]
impl crate::pen::Write for Page {
    fn measure(&mut self, _: &mut Cx, _: u32, _: &Words, _: i32, _: bool) -> (i32, i32, u64) { match *self {} }
    fn place(&mut self, _: &mut Cx, _: u32, _: Rect, _: Rect) -> u64 { match *self {} }
    fn show(&self, _: Rect, _: crate::Role, _: &mut Canvas) { match *self {} }
    fn wants(&mut self, _: &mut crate::touch::Want) { match *self {} }
    fn hears(&mut self, _: &mut Cx, _: u32, _: Heard) -> Said { match *self {} }
    fn writes(&self) -> (&str, [usize; 4], Rect) { match *self {} }
    fn over(&self) -> ([Rect; 2], Option<&Board>) { match *self {} }
    fn show_over(&mut self, _: &View, _: &mut Keep, _: &mut Canvas) { match *self {} }
}
macro_rules! rare { ($($(#[$says:meta])* $name:ident $($feature:literal)*;)*) => { $(
    #[cfg(any($(feature = $feature),*))] $(#[$says])* pub(crate) type $name<T> = Option<T>;
    #[cfg(not(any($(feature = $feature),*)))] pub(crate) type $name<T> = Nil<T>;
)* } }
rare! {
    /// Frosted glass.
    Blur "blur";
    /// A place to look at closely.
    Zooms "zoom";
    /// What a finger can mean besides a tap, and what lies over the screen while a person is about it.
    Hands "hands" "along" "trace";
}
/// The words of `tree.rs` that an app has to name, for one that has not: nobody can call them, nothing is left of them, and the compiler
/// says what is missing, and where.
macro_rules! unnamed { ($($feature:literal $is:ident $says:literal [$($on:tt)*] $(fn $word:ident $takes:tt -> $gives:ty;)*)*) => {
    #[doc(hidden)]
    #[allow(non_camel_case_types)]
    pub mod named { $(#[cfg(not(feature = $feature))] #[diagnostic::on_unimplemented(message = "the app has not named this ability of carb: it stands at `carb` in the Cargo.toml", label = $says)] pub trait $is {})* }
    $(#[cfg(not(feature = $feature))]
    impl $($on)* { $(#[doc(hidden)] pub fn $word $takes -> $gives where S: named::$is { loop {} })* })*
} }
unnamed! {
    "write" write "features = [\"write\"]" [<S, M> Build<S, (), M>]
        fn write(&mut self, _: fn(&S, (), &mut Out), _: fn(&mut S, String)) -> Made<'_, S, (), M, Pen>;
    "page" page "features = [\"page\"]" [<S, M> Build<S, (), M>]
        fn page(&mut self, _: fn(&S, ()) -> bool, _: M, _: impl FnOnce(&mut Self)) -> ();
    "zoom" zoom "features = [\"zoom\"]" [<S, M> Build<S, (), M>]
        fn zoom(&mut self, _: i16, _: fn(&mut Build<S, crate::Inside, M>)) -> Made<'_, S, (), M>;
    "text_with" text_with "features = [\"text_with\"]" [<S, K: Copy, M> Build<S, K, M>]
        fn text_with(&mut self, _: impl Fn(&S, K, &mut Out) + 'static, _: impl Fn(&S, K) -> Role + 'static) -> Made<'_, S, K, M>;
    "hands" hands "features = [\"hands\"]" [<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T>]
        fn double(self, _: M) -> Self;
        fn double_with(self, _: fn(K) -> M) -> Self;
        fn hold(self, _: M) -> Self;
        fn hold_with(self, _: fn(K) -> M) -> Self;
    "along" along "features = [\"along\"]" [<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T>]
        fn along(self, _: impl Fn(K, i32) -> M + 'static) -> Self;
    "trace" trace "features = [\"trace\"]" [<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T>]
        fn traces(self, _: impl Sized) -> Self;
    "carry" carry "features = [\"carry\"]" [<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T>]
        fn takes(self, _: fn(K, M) -> Option<M>) -> Self;
        fn sorts(self, _: fn(K, M, bool) -> Option<M>) -> Self;
        fn carry(self, _: M) -> Self;
        fn carry_with(self, _: fn(K) -> M) -> Self;
    "menu" menu "features = [\"menu\"]" [<S, K: Copy, M: Copy, T> Made<'_, S, K, M, T>]
        fn menu(self, _: fn(&S, K, &mut Menu<M>)) -> Self;
    "blur" blur "features = [\"blur\"]" [<S, M, T> Made<'_, S, (), M, T>]
        fn blur(self, _: i16) -> Self;
    "spread" spread "features = [\"spread\"]" [<S, K, M> Made<'_, S, K, M, Many>]
        fn spread(self, _: impl Sized) -> Self;
}
