//! One person out of those the owner of the machine knows. The system shows its own list, and the app gets the one that was
//! chosen and nothing of the others: so nobody is asked for a permission.
//!
//! ```ignore
//! if p.people.can() { button(…, Msg::Person) }      // on a tap: p.people.ask(What::Phone)
//! while let Some(one) = page.people.take() { … }    // in `news`
//! ```
//! Windows and Linux have no such list that every program may show, and of the browsers only that of Android has: there `can` says no.
//!
//! Where there is none: `can` is `false`.
#![no_std]
#[cfg(test)] extern crate std;
extern crate alloc;
use alloc::{string::String, vec::Vec};
use carb::{Grow, Last};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};
carb::sys!(android web);

/// What is wanted of them. Whoever has several of it is asked which.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum What { Phone, Mail }
#[derive(Clone, PartialEq, Eq, Default, Debug)]
/// Whom the person has chosen.
pub struct Person { pub name: String, /** the number or the address, as it was once written down */ pub at: String }
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
/// What became of the last question.
pub enum Said {
    #[default] Nothing,
    /// The list is on the screen.
    Waits,
    /// `take`.
    Here,
    /// The owner has turned away.
    No,
    /// There is no such list.
    Cannot,
}
/// `default()`: a list with one person in it, for the laws.
#[derive(Default)]
pub struct People { live: bool, said: Said, came: Vec<Person> }
impl People {
    /// Those of this machine. Once, where the app starts.
    pub fn open() -> People { sys::open(); People { live: true, ..People::default() } }
    /// Whether there is such a list here.
    pub fn can(&self) -> bool { !self.live || sys::can() }
    /// Shows it; after a tap, or a browser does not.
    pub fn ask(&mut self, what: What) {
        if self.live { SAID.store(Said::Waits as u32, Relaxed); if !sys::ask(what) { SAID.store(Said::Cannot as u32, Relaxed) } return }
        self.said = Said::Here;
        self.came.add(person("Ada", match what { What::Phone => "+1 555 0100", What::Mail => "ada@example.org" }))
    }
    /// Who was chosen, once.
    pub fn take(&mut self) -> Option<Person> { if self.live { CAME.take() } else { self.came.pop() } }
    /// What came of the last question.
    pub fn said(&self) -> Said {
        if !self.live { return self.said }
        use Said::*;
        [Nothing, Waits, Here, No, Cannot].into_iter().find(|s| *s as u32 == SAID.load(Relaxed)).unwrap_or(Cannot)
    }
}
static SAID: AtomicU32 = AtomicU32::new(0);
static CAME: Last<Person> = Last::new();
fn person(name: &str, at: &str) -> Person { let mut p = Person::default(); p.name.add(name); p.at.add(at); p }
/// The one that was chosen; nothing of it: the owner has turned away.
#[allow(dead_code)]
fn came(name: &str, at: &str) {
    let none = name.is_empty() && at.is_empty();
    if !none { CAME.put(person(name, at)) }
    SAID.store(if none { Said::No } else { Said::Here } as u32, Relaxed)
}
#[test]
fn the_chosen_one_comes_once() {
    let mut p = People { live: true, ..People::default() };
    came("", "");
    assert_eq!((p.said(), p.take()), (Said::No, None));
    came("Ада", "12");
    assert_eq!((p.said(), p.take(), p.take()), (Said::Here, Some(person("Ада", "12")), None));
}
