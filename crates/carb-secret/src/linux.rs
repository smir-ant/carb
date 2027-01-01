//! The keyring of the desktop: GNOME, KDE and KeePassXC answer to the same name on the bus. It is opened with the sign-in, or the
//! person opens it now, in a window of the desktop.
use super::{MOST, Said, came, said};
use alloc::{boxed::Box, string::String, vec::Vec};
use carb::{Grow, one, own};
use carb_linux::{Turn, app, aside, bus::{Bus, Get, Put}, news};
/// What is to be done with the one of this name.
enum Does { Keep(Vec<u8>), Forget, Ask }
/// One after the other, and the program does not end before: a secret that is to be kept is kept.
static TURN: Turn = Turn::new();
pub fn open() {}
pub fn keep(name: &str, what: &[u8]) { let mut b = Vec::new(); b.add(what); wish(name, Does::Keep(b)) }
pub fn forget(name: &str) { wish(name, Does::Forget) }
pub fn ask(name: &str) { wish(name, Does::Ask) }
fn wish(name: &str, does: Does) {
    let n = one(&[name]);
    TURN.add(Box::new(move || { said(Ring::new(app()[1]).ok_or(Said::Cannot).and_then(|mut r| r.does(&n, does)).err().unwrap_or(Said::Done)); news() }), aside)
}
const WHO: &str = "org.freedesktop.secrets";
const SERVICE: [&str; 2] = ["/org/freedesktop/secrets", "org.freedesktop.Secret.Service"];
const DEFAULT: &str = "/org/freedesktop/secrets/aliases/default";
struct Ring<'a> { bus: Bus, session: String, app: &'a str }
impl<'a> Ring<'a> {
    fn new(app: &'a str) -> Option<Ring<'a>> {
        let mut bus = Bus::session()?;
        bus.listen("type='signal',interface='org.freedesktop.Secret.Prompt',member='Completed'");
        bus.watch(WHO);
        let mut r = Ring { bus, session: String::new(), app };
        // in the clear, on a line that belongs to this person alone
        let b = put(|b| { b.s("plain").g("s").s(""); });
        r.session = r.call(SERVICE, "OpenSession", "sv", b, |mut b| { b.skip("v", 3); own(b.s()) })?;
        Some(r)
    }
    /// `None`: it said no, or there is nobody.
    fn call<T>(&mut self, [path, about]: [&str; 2], what: &str, kinds: &str, body: Put, mut f: impl FnMut(Get<'_>) -> T) -> Option<T> {
        let (asked, mut said) = (self.bus.call([WHO, path, about, what], kinds, body), None);
        loop {
            // whoever does not answer in half a minute has lost his way
            if !self.bus.waits(30_000)? { return None }
            let there = self.bus.hear(|m| if m.answers == asked { said = Some((!m.failed).then(|| f(m.body))) });
            if let Some(s) = said { return s }
            if !there { return None }
        }
    }
    /// The question of the desktop at this place, if there is one. `false`: the person has turned away.
    fn prompt(&mut self, at: &str) -> bool {
        if at.len() < 2 { return true }
        self.bus.call([WHO, at, "org.freedesktop.Secret.Prompt", "Prompt"], "s", put(|b| { b.s(""); }));
        let mut said = None;
        while said.is_none() && self.bus.waits(-1).is_some() && self.bus.hear(|mut m| if m.member == "Completed" && m.path == at { said = Some(m.body.u() == 0) } else if m.leaves() == Some(true) { said = Some(false) }) {}
        said == Some(true)
    }
    fn unlock(&mut self, what: &str) -> bool {
        self.call(SERVICE, "Unlock", "ao", put(|b| { b.many(4, |b| { b.s(what); }); }), |mut b| { b.skip("ao", 3); own(b.s()) }).is_some_and(|at| self.prompt(&at))
    }
    fn whose(&self, b: &mut Put, name: &str) { b.many(8, |b| { b.one().s("app").s(self.app); b.one().s("name").s(name); }); }
    /// The one of this name, open: `Err`: there is none, or it stays closed.
    fn finds(&mut self, name: &str) -> Result<String, Said> {
        let mut b = Put::default();
        self.whose(&mut b, name);
        let [open, closed] = self.call(SERVICE, "SearchItems", "a{ss}", b, |mut b| [(); 2].map(|()| own(b.many(4).s()))).ok_or(Said::Cannot)?;
        if !open.is_empty() { return Ok(open) }
        if closed.is_empty() { return Err(Said::None) }
        if self.unlock(&closed) { Ok(closed) } else { Err(Said::No) }
    }
    fn does(&mut self, name: &str, does: Does) -> Result<(), Said> {
        const ITEM: &str = "org.freedesktop.Secret.Item";
        match does {
            Does::Keep(what) => {
                // without a keyring that is meant for all, one is made, and the person gives it a password
                let there = self.call([SERVICE[0], SERVICE[1]], "ReadAlias", "s", put(|b| { b.s("default"); }), |mut b| b.s().len() > 1).ok_or(Said::Cannot)?;
                if !there {
                    let b = put(|b| { b.many(8, |b| { b.one().s("org.freedesktop.Secret.Collection.Label").g("s").s("Default"); }).s("default"); });
                    let at = self.call(SERVICE, "CreateCollection", "a{sv}s", b, |mut b| { b.s(); own(b.s()) }).ok_or(Said::Cannot)?;
                    if !self.prompt(&at) { return Err(Said::No) }
                }
                if !self.unlock(DEFAULT) { return Err(Said::No) }
                let mut b = Put::default();
                b.many(8, |b| {
                    b.one().s("org.freedesktop.Secret.Item.Label").g("s").s(name);
                    b.one().s("org.freedesktop.Secret.Item.Attributes").g("a{ss}");
                    self.whose(b, name)
                });
                b.one().s(&self.session).many(1, |_| {}).many(1, |b| for x in &what { b.b(*x); }).s("application/octet-stream").u(1);
                let at = self.call([DEFAULT, "org.freedesktop.Secret.Collection"], "CreateItem", "a{sv}(oayays)b", b, |mut b| { b.s(); own(b.s()) }).ok_or(Said::Cannot)?;
                if self.prompt(&at) { Ok(()) } else { Err(Said::No) }
            }
            Does::Forget => {
                let at = match self.finds(name) { Err(Said::None) => return Ok(()), at => at? };
                let at = self.call([&at, ITEM], "Delete", "", Put::default(), |mut b| own(b.s())).ok_or(Said::Cannot)?;
                if self.prompt(&at) { Ok(()) } else { Err(Said::No) }
            }
            Does::Ask => {
                let at = self.finds(name)?;
                let what = self.call([&at, ITEM], "GetSecret", "o", put(|b| { b.s(&self.session); }), |mut b| {
                    b.one();
                    b.s();
                    b.skip("ay", 3);
                    // as many as there can be, whatever the other side says
                    carb::gather((0..b.u().min(MOST as u32)).map(|_| b.b()))
                }).ok_or(Said::Cannot)?;
                came(name, &what);
                Err(Said::Here)
            }
        }
    }
}
fn put(f: impl FnOnce(&mut Put)) -> Put { let mut b = Put::default(); f(&mut b); b }
