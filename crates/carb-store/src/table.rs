//! The words an app uses. Tables, fields and lists are declared once, in `keep!`; a field of another table or a value of
//! another type does not compile.
use crate::{Store, wire::{DEAD, Fact, Val, put_cell}};
use alloc::vec::Vec;
use core::marker::PhantomData;

/// A type a field may have. What is on the disk may be older than the type, so reading never fails: another kind of value
/// reads as zero.
pub trait Kind: 'static {
    /// What the app has of it.
    type V<'a>: Copy;
    /// How `kept.txt` calls it.
    const NAME: &'static str;
    /// For the file.
    fn to<'a>(v: Self::V<'a>) -> Val<'a>;
    /// Out of the file.
    fn of<'a>(v: Val<'a>) -> Self::V<'a>;
}
macro_rules! numbers { ($($t:ty),*) => { $(impl Kind for $t {
    type V<'a> = $t;
    const NAME: &'static str = stringify!($t);
    fn to<'a>(v: $t) -> Val<'a> { Val::Int(v as u64) }
    fn of<'a>(v: Val<'a>) -> $t { if let Val::Int(x) = v { x as $t } else { 0 } }
})* } }
numbers!(u8, u16, u32, u64);
impl Kind for bool {
    type V<'a> = bool;
    const NAME: &'static str = "bool";
    fn to<'a>(v: bool) -> Val<'a> { Val::Int(v as u64) }
    fn of<'a>(v: Val<'a>) -> bool { matches!(v, Val::Int(1..)) }
}
impl Kind for i64 {
    type V<'a> = i64;
    const NAME: &'static str = "signed";
    fn to<'a>(v: i64) -> Val<'a> { Val::Int((v << 1 ^ v >> 63) as u64) }
    fn of<'a>(v: Val<'a>) -> i64 { let x = u64::of(v); (x >> 1) as i64 ^ -((x & 1) as i64) }
}
/// A kind of cell: a text.
pub struct Text;
impl Kind for Text {
    type V<'a> = &'a str;
    const NAME: &'static str = "text";
    fn to<'a: 'a>(v: &'a str) -> Val<'a> { Val::Bytes(v.as_bytes()) }
    fn of<'a>(v: Val<'a>) -> &'a str { if let Val::Bytes(b) = v { b.utf8_chunks().next().map_or("", |c| c.valid()) } else { "" } }
}
impl<K: Kind> Kind for Option<K> {
    type V<'a> = Option<K::V<'a>>;
    const NAME: &'static str = K::NAME;
    fn to<'a>(v: Self::V<'a>) -> Val<'a> { v.map_or(Val::Null, K::to) }
    fn of<'a>(v: Val<'a>) -> Self::V<'a> { (v != Val::Null).then(|| K::of(v)) }
}
/// The name of a row: when and where it was born. No other row on any device ever has the same.
pub struct Id<R>(u64, PhantomData<fn() -> R>);
impl<R> Id<R> {
    /// From outside: an alarm, a link. There may be no such row any more.
    pub const fn new(x: u64) -> Self { Id(x, PhantomData) }
    /// Its number, for whoever has to send it out of the app: a notice, an address.
    pub const fn raw(self) -> u64 { self.0 }
}
impl<R> Clone for Id<R> { fn clone(&self) -> Self { *self } }
impl<R> Copy for Id<R> {}
impl<R> PartialEq for Id<R> { fn eq(&self, o: &Self) -> bool { self.0 == o.0 } }
impl<R> Eq for Id<R> {}
impl<R: 'static> Kind for Id<R> {
    type V<'a> = Id<R>;
    const NAME: &'static str = "row";
    fn to<'a>(v: Id<R>) -> Val<'a> { Val::Int(v.0) }
    fn of<'a>(v: Val<'a>) -> Id<R> { Id::new(u64::of(v)) }
}
/// A table of `keep!`: rows, each with a number of its own.
pub trait Table: 'static { /** Its number on the disk. */ const ID: u8; }
/// A table of one row that is always there: settings.
pub trait Single: Table {}
/// Everything a new row begins with.
/// A row that is not there yet, with all its cells: `keep!` makes a type of it.
pub trait New { /** Of this table. */ type R: Table; /** Writes its cells. */ fn cells(&self, w: &mut Vec<u8>, row: u64, stamp: u64); }
/// A cell of a table: `Task::title`.
pub struct Field<R, K> { tag: u8, _p: PhantomData<fn() -> (R, K)> }
impl<R, K: Kind> Field<R, K> {
    /// By its number on the disk.
    pub const fn new(tag: u8) -> Self { Field { tag, _p: PhantomData } }
    #[doc(hidden)] pub fn cell(self, w: &mut Vec<u8>, row: u64, stamp: u64, v: K::V<'_>) { put_cell(w, row, self.tag, stamp, K::to(v)) }
}
impl<R, K> Clone for Field<R, K> { fn clone(&self) -> Self { *self } }
impl<R, K> Copy for Field<R, K> {}
/// A row as it is now.
pub struct Row<'a, R>(Fact<'a>, PhantomData<fn() -> R>);
impl<'a, R> Row<'a, R> {
    #[doc(hidden)] pub fn new(f: Fact<'a>) -> Self { Row(f, PhantomData) }
    /// By which it is found again.
    pub fn id(&self) -> Id<R> { Id::new(self.0.row) }
    /// What a cell of it says; one that was never written says 0, `false` or an empty text.
    pub fn get<K: Kind>(&self, f: Field<R, K>) -> K::V<'a> { K::of(self.0.cell(f.tag)) }
}
/// Rows a function gives a key for, in the order of the keys. The store keeps it so with every change: a filter, an order
/// and a count that nobody has to bring up to date.
pub struct List { pub(crate) table: u8, pub(crate) key: fn(Fact<'_>) -> Option<[u64; 2]> }
impl List { #[doc(hidden)] pub const fn new(table: u8, key: fn(Fact<'_>) -> Option<[u64; 2]>) -> Self { List { table, key } } }
/// The name of a list.
pub struct Of<R>(usize, PhantomData<fn() -> R>);
impl<R> Of<R> { #[doc(hidden)] pub const fn new(at: usize) -> Self { Of(at, PhantomData) } }
impl<R> Clone for Of<R> { fn clone(&self) -> Self { *self } }
impl<R> Copy for Of<R> {}

impl Store {
    /// A new row, with all its cells.
    pub fn add<N: New>(&mut self, new: N) -> Id<N::R> {
        let (row, mut cells) = (self.stamp(), Vec::new());
        new.cells(&mut cells, row, row);
        self.says(Fact { table: N::R::ID, row, cells: &cells });
        Id::new(row)
    }
    /// `None`: deleted, or never there.
    pub fn get<R: Table>(&self, id: Id<R>) -> Option<Row<'_, R>> { self.fact(R::ID, id.0).filter(|f| !f.dead()).map(Row::new) }
    /// `false`, here and below: there is no such row.
    pub fn put<R: Table, K: Kind>(&mut self, id: Id<R>, f: Field<R, K>, v: K::V<'_>) -> bool { self.get(id).is_some() && { self.cell(R::ID, id.0, f.tag, K::to(v)); true } }
    /// Takes a row away, on every device; `false`: there was none.
    pub fn delete<R: Table>(&mut self, id: Id<R>) -> bool { self.get(id).is_some() && { self.cell(R::ID, id.0, DEAD, Val::Int(1)); true } }
    /// Takes a deletion back: the last one for as long as the app runs, one before it until the file is written anew.
    pub fn restore<R: Table>(&mut self, id: Id<R>) -> bool { self.revive(R::ID, id.0) }
    /// A setting.
    pub fn one<R: Single, K: Kind>(&self, f: Field<R, K>) -> K::V<'_> { K::of(self.fact(R::ID, 0).map_or(Val::Null, |r| r.cell(f.tag))) }
    /// Writes a cell of a `single`.
    pub fn set<R: Single, K: Kind>(&mut self, f: Field<R, K>, v: K::V<'_>) { self.cell(R::ID, 0, f.tag, K::to(v)) }
    /// How many rows a list has.
    pub fn count<R>(&self, l: Of<R>) -> u32 { self.list(l.0).len() as u32 }
    /// The row at this place of a list, from 0.
    pub fn nth<R>(&self, l: Of<R>, n: u32) -> Option<Id<R>> { self.list(l.0).get(n as usize).map(|[_, _, row]| Id::new(*row)) }
}
/// What stands on the disk under each number: table, tag, names, kind. Read by `carb_laws::keeps`, never by the app.
pub type Shape = &'static [(u8, u8, &'static str, &'static str, &'static str)];
/// What `keep!` declares.
pub trait Keep { /** Its lists. */ const LISTS: &'static [List]; /** Its tables and their cells, for `kept.txt`. */ const SHAPE: Shape; }
/// Numbers of tables and tags are 1 to 63; one number is one table, and in it one tag is one field. In any order: what an
/// app comes to keep later gets a number that nobody has.
pub const fn each_once(s: Shape) -> bool {
    let mut i = 0;
    while i < s.len() {
        if s[i].0 == 0 || s[i].0 > 63 || s[i].1 == 0 || s[i].1 > 63 { return false }
        let mut j = 0;
        while j < i {
            if s[i].0 == s[j].0 && (s[i].1 == s[j].1 || !same(s[i].2.as_bytes(), s[j].2.as_bytes())) { return false }
            j += 1;
        }
        i += 1;
    }
    true
}
const fn same(a: &[u8], b: &[u8]) -> bool {
    let mut i = 0;
    while i < a.len() && i < b.len() { if a[i] != b[i] { return false } i += 1; }
    a.len() == b.len()
}
/// Declares all an app keeps, in one place, as it is done here:
///
/// ```ignore
/// use carb::store::Text;
/// carb::store::keep! { pub Kept;
///     table Task, NewTask = 1 { title: Text = 1, day: u32 = 2, done: bool = 3 }
///     single Settings = 2 { dark: Option<bool> = 1 }
///     list OPEN: Task = |t| (!t.get(Task::done)).then(|| [t.get(Task::day).into(), 0]);
/// }
/// ```
///
/// The numbers are on the disk of every person for ever, the names are not. A field that is new reads as zero, or `None`,
/// in older rows; a field that is no longer needed leaves its number unused. A field is a `Text`, `bool`, `u8`, `u16`, `u32`, `u64`, `i64`,
/// an `Id` of a row, or an `Option` of one of these.
#[macro_export]
macro_rules! keep {
    ($vis:vis $all:ident;
        $(table $r:ident, $n:ident = $id:literal { $($f:ident: $k:ty = $tag:literal),* $(,)? })*
        $(single $s:ident = $sid:literal { $($sf:ident: $sk:ty = $stag:literal),* $(,)? })*
        $(list $l:ident: $lr:ident = |$t:ident| $e:expr;)*
    ) => {
        $vis struct $all;
        $($vis struct $r;
        impl $crate::Table for $r { const ID: u8 = $id; }
        #[allow(non_upper_case_globals)] impl $r { $(pub const $f: $crate::Field<$r, $k> = $crate::Field::new($tag);)* }
        #[derive(Clone, Copy)] $vis struct $n<'a> { $(pub $f: <$k as $crate::Kind>::V<'a>),* }
        impl $crate::New for $n<'_> {
            type R = $r;
            fn cells(&self, w: &mut $crate::Bytes, row: u64, stamp: u64) { $($r::$f.cell(w, row, stamp, self.$f);)* }
        })*
        $($vis struct $s;
        impl $crate::Table for $s { const ID: u8 = $sid; }
        impl $crate::Single for $s {}
        #[allow(non_upper_case_globals)] impl $s { $(pub const $sf: $crate::Field<$s, $sk> = $crate::Field::new($stag);)* })*
        #[allow(non_camel_case_types, clippy::upper_case_acronyms)] enum Place { $($l),* }
        $($vis const $l: $crate::Of<$lr> = $crate::Of::new(Place::$l as usize);)*
        impl $crate::Keep for $all {
            const LISTS: &'static [$crate::List] = &[$($crate::List::new(<$lr as $crate::Table>::ID, |f| { let $t = $crate::Row::<$lr>::new(f); $e })),*];
            const SHAPE: $crate::Shape = &[$($(($id, $tag, stringify!($r), stringify!($f), <$k as $crate::Kind>::NAME),)*)* $($(($sid, $stag, stringify!($s), stringify!($sf), <$sk as $crate::Kind>::NAME),)*)*];
        }
        const _: () = assert!($crate::each_once(<$all as $crate::Keep>::SHAPE), "tables and tags are 1 to 63, each number once");
    };
}
