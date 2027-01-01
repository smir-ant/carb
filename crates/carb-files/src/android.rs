use crate::{CAME, File, How, MOST, Pick, Said, begin, came, end, endings, letters, named, whole};
use carb::Last;
use alloc::{string::String, vec::Vec};
use core::sync::atomic::Ordering::Relaxed;
/// What waits for its place, by the wish.
static GOES: Last<Vec<(u32, Vec<u8>)>> = Last::new();
mod java {
    use carb_android::java::JString;
    carb_android::part! { "carb/files/Files";
        java { fn begin(); fn pick(n: i32, what: &str, some: i32); fn save(n: i32, name: &str); fn whole(); }
        rust {
            begins(_e) -> i32 { crate::begin() as i32 }
            came(e, name: JString, file: i32, length: i64, size: i64, how: i32) -> i32 { super::read(&e.string(name), file, length, size, how) as i32 }
            text(e, title: JString, text: JString) -> () { super::text(&e.string(title), e.string(text)); carb_android::news() }
            give(_e, n: i32, file: i32) -> i32 { super::give(n as u32, file) as i32 }
            over(_e, n: i32, said: i32) -> () { crate::end(n as u32, crate::of(said as u32)); carb_android::news() }
        }
    }
}
pub fn open() { java::open(); java::begin(); }
pub fn pick(n: u32, what: Pick, some: bool) {
    let ends = endings(what, "", ",");
    if java::pick(n as i32, if what == Pick::Pictures { "image/*" } else { &ends }, some as i32) == 0 { end(n, Said::Failed) }
}
pub fn save(n: u32, name: String, bytes: Vec<u8>) { GOES.add((n, bytes)); if java::save(n as i32, &name) == 0 { end(n, Said::Failed) } }
fn give(n: u32, file: i32) -> bool {
    let mut ok = false;
    // one thread at a time gives; another wish may lie there already
    for (of, b) in letters(&GOES) { if of == n { ok = carb_posix::put(file, &b) } else { GOES.add((of, b)) } }
    ok
}
fn read(name: &str, file: i32, length: i64, size: i64, how: i32) -> Said {
    if usize::try_from(length.max(size)).is_ok_and(|n| n > MOST.load(Relaxed)) { return Said::TooLarge }
    let length = usize::try_from(length).unwrap_or(usize::MAX);
    let all = whole(|to| { let n = if to.len() < length { carb_posix::more(file, to)? } else { 0 }; to.truncate(length); Some(n) });
    let all = if java::whole() != 0 { all } else { all.and(Err(Said::Failed)) };
    came(name, match how { 0 => How::Picked, 1 => How::Dropped, _ => How::Sent }, all)
}
fn text(title: &str, text: String) {
    let n = begin();
    if text.len() > MOST.load(Relaxed) { return end(n, Said::TooLarge) }
    CAME.add(File { name: if title.is_empty() { String::new() } else { named(title) }, bytes: text.into_bytes(), how: How::Text });
    end(n, Said::Done)
}
