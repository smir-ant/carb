use super::*;
use std::{sync::Mutex, vec::Vec};

/// The statics are one for the whole program, and tests run side by side.
static ONE: Mutex<()> = Mutex::new(());
pub fn one() -> std::sync::MutexGuard<'static, ()> { let one = ONE.lock().unwrap_or_else(|e| e.into_inner()); MAY.is(May::NOTHING); SIDE.store(0, Relaxed); carb::seen(true); one }
/// One look through the screen, and what is read in it.
pub fn looks<T>(f: impl FnOnce() -> T) -> T { carb::look(0, f).0 }

/// A picture two wide and two high comes from this side.
fn sees(by: u32, write: impl FnOnce(&mut [u32])) -> bool { let Some(mut px) = room(4) else { return false }; write(&mut px); super::sees(by, 2, px) }
#[test] fn it_sees_only_while_it_is_shown() {
    let _one = one();
    let mut c = Camera { live: true, ..Camera::default() };
    assert_eq!((c.may(), looks(|| c.see(Side::Back).is_none()), MAY.works()), (false, true, false), "nobody was asked, and it works");
    MAY.is(May::YES);
    assert!(c.may() && !MAY.works(), "to ask how it stands is not to look");
    assert!(!sees(0, |_| ()), "nobody looks, and a picture comes");
    assert!(looks(|| c.see(Side::Back).is_none() && c.said() == Said::Waits));
    assert!(MAY.works() && sees(0, |p| p.fill(0xFF00_0001)) && looks(|| c.see(Side::Back).is_none()));
    assert!(c.take().is_none() && c.said() == Said::Works);
    assert_eq!(looks(|| c.see(Side::Back)).map(|d| (d.w(), d.h(), d.px()[0])), Some((2, 2, 0xFF00_0001)));
    // the screen shows something else
    looks(|| ());
    assert!(!MAY.works());
    c.take();
    assert!(c.now.is_none(), "it stands still, and what it saw last is still there");
}
#[test] fn a_photo_that_was_asked_for_is_taken() {
    let _one = one();
    let mut c = Camera { live: true, ..Camera::default() };
    let begins = |c: &Camera| { carb::seen(true); MAY.is(May::YES); looks(|| c.see(Side::Back).is_some()); SHOOTS.store(true, Relaxed); SINCE.is_due(0); looks(|| ()); };
    begins(&c);
    // the person goes on to where it will stand, and back, and on again
    assert!(MAY.works(), "a photo was asked for, and the camera stops before it is there");
    looks(|| c.see(Side::Front).is_some());
    assert_eq!(SIDE.load(Relaxed), 0, "a photo of this side was asked for, and the other one looks");
    looks(|| ());
    c.take();
    looks(|| ());
    assert!(MAY.works());
    PHOTO.put([1].into());
    assert_eq!(c.take(), Some([1].into()));
    looks(|| ());
    assert!(!MAY.works(), "the photo is there, and the camera goes on unseen");
    looks(|| c.see(Side::Front).is_some());
    assert_eq!(SIDE.load(Relaxed), 1);
    // one that gets lost on its way is not waited for, and nobody has to wake the window for that
    begins(&c);
    assert_eq!((carb::look(4000, || ()).1, MAY.works()), (1000, true), "a photo that never comes keeps the camera, or a slow one is not waited for");
    carb::look(5000, || ());
    assert!(!MAY.works() && !SHOOTS.load(Relaxed), "a photo that never comes keeps the camera");
    // the window goes, the person does not let it any more, or the camera falls: nothing waits
    for ends in [|| carb::seen(false), || MAY.is(May::NO), || MAY.is(May::BUSY)] {
        begins(&c);
        assert!(MAY.works());
        ends();
        c.take();
        if carb::is_seen() { looks(|| ()) }
        assert!(!MAY.works() && !SHOOTS.load(Relaxed), "there is no camera, or nobody at the window, and it goes on for a photo");
    }
}
#[test] fn what_one_side_sees_is_not_shown_for_the_other() {
    let _one = one();
    let mut c = Camera { live: true, ..Camera::default() };
    MAY.is(May::YES);
    looks(|| c.see(Side::Back).is_some());
    sees(0, |_| ());
    c.take();
    assert!(looks(|| c.see(Side::Back).is_some()) && looks(|| c.see(Side::Front).is_none()));
    // the last ones of the other side may still come
    sees(0, |_| ());
    c.take();
    assert!(looks(|| c.see(Side::Front).is_none()));
    sees(1, |_| ());
    c.take();
    assert!(looks(|| c.see(Side::Front).is_some()));
}
#[test] fn the_newest_is_shown_and_no_room_is_asked_for_twice() {
    let _one = one();
    let mut c = Camera { live: true, ..Camera::default() };
    MAY.is(May::YES);
    looks(|| c.see(Side::Back).is_some());
    let mut rooms: Vec<usize> = Vec::new();
    for i in 0..30u32 {
        sees(0, |p| { if !rooms.contains(&p.as_ptr().addr()) { rooms.push(p.as_ptr().addr()) } p.fill(i) });
        if i % 3 != 1 { c.take(); assert_eq!(looks(|| c.see(Side::Back).map(|d| d.px()[0])), Some(i)) }
    }
    assert!(rooms.len() < 4, "{} rooms for pictures", rooms.len());
}
#[test] fn who_has_refused_is_not_watched() {
    let _one = one();
    let mut c = Camera { live: true, ..Camera::default() };
    for n in [May::NO, May::CANNOT] {
        MAY.is(May::YES);
        looks(|| c.see(Side::Back).is_some());
        sees(0, |_| ());
        MAY.is(n);
        c.take();
        assert!(looks(|| c.see(Side::Back).is_none()) && !MAY.works());
    }
    MAY.is(May::BUSY);
    looks(|| c.see(Side::Back).is_some());
    assert!(c.said() == Said::Busy && MAY.works(), "it waits for the other app to let go");
}
#[test] fn in_the_laws_it_sees_as_soon_as_it_is_asked() {
    let _one = one();
    let mut c = Camera::default();
    assert!(c.see(Side::Front).is_none() && c.said() == Said::Nothing);
    c.ask();
    assert!(c.see(Side::Front).is_some() && c.see(Side::Back).is_some() && c.said() == Said::Works);
    c.snap();
    assert!(c.take().is_some() && c.take().is_none());
}
/// What is written here, others read: Windows with its own part for that, Linux with ours.
#[test] fn a_photo_is_a_file_that_others_read() {
    let mut images = carb_image::Images::open();
    // soft and hard edges, all colours, and sizes that end within a block; no size at all is no file
    for [w, h] in [[1, 1], [16, 16], [17, 33], [200, 131]] {
        let px: Vec<u32> = (0..w * h).map(|i| { let (x, y) = (i % w, i / w); let half = if x * 2 < w { 60 } else { 200 }; u32::from_le_bytes([(x * 255 / w) as u8, (y * 255 / h) as u8, half, 255]) }).collect();
        let file = jpeg::of(w, &px);
        assert!(file.len() < 2000 + w * h, "{} bytes for {w}x{h}", file.len());
        // a camera leaves the tables out, and here they come back, as they were
        let (mut bare, mut i) = (Vec::from(&file[..2]), 2);
        while file[i + 1] != 0xda { let n = 2 + u16::from_be_bytes([file[i + 2], file[i + 3]]) as usize; if file[i + 1] != 0xc4 { bare.extend(&file[i..i + n]) } i += n }
        bare.extend(&file[i..]);
        assert!(bare.len() + 400 < file.len() && jpeg::whole(&bare) == file && jpeg::whole(&file) == file && jpeg::whole(&[1, 2, 3]) == [1, 2, 3]);
        images.read(file, (4000, 4000));
        let back = loop { if let Some((_, p)) = images.take() { break p.expect("a picture") } std::thread::sleep(std::time::Duration::from_millis(2)) };
        assert_eq!((back.w(), back.h()), (w as i32, h as i32));
        let off = |f: fn(u8, u8) -> f64| px.iter().zip(back.px()).flat_map(|(a, b)| a.to_le_bytes().into_iter().zip(b.to_le_bytes())).map(|(a, b)| f(a, b)).sum::<f64>() / (w * h * 4) as f64;
        // it is written with a loss, and the colours for every four points: but on the whole nothing is darker or lighter
        assert!(off(|a, b| a.abs_diff(b) as f64) < 4.0 && off(|a, b| a as f64 - b as f64).abs() < 0.7, "{w}x{h}: {:.2} {:.2}", off(|a, b| a.abs_diff(b) as f64), off(|a, b| a as f64 - b as f64));
    }
    assert!(jpeg::of(0, &[]).is_empty() && jpeg::of(70000, &[0; 70000]).is_empty());
}
/// What a camera looks at in the tests: four corners of four colours.
#[allow(dead_code)] pub const CORNERS: [[u8; 3]; 4] = [[208, 32, 140], [18, 171, 52], [230, 120, 10], [20, 60, 220]];
/// Each corner is where it belongs, or left for right.
#[allow(dead_code)] pub fn quarters(d: &Drawing, [w, h]: [i32; 2], mirror: bool) {
    assert_eq!((d.w(), d.h()), (w, h));
    for (i, want) in CORNERS.iter().enumerate() {
        let (x, y) = (if (i % 2 == 1) != mirror { 3 } else { 1 }, if i > 1 { 3 } else { 1 });
        let is = d.px()[(h * y / 4 * w + w * x / 4) as usize].to_le_bytes();
        assert!(is[3] == 255 && want.iter().zip(is).all(|(a, b)| a.abs_diff(b) < 12), "corner {i}, mirror {mirror}: {is:?} and not {want:?}");
    }
}
/// It goes on for as long as it takes, and nobody waits: what comes meanwhile it does not see.
#[test] fn whoever_looks_aside_keeps_nobody() {
    static GO: Mutex<u32> = Mutex::new(0);
    static SAW: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    let _one = one();
    let c = Camera { live: true, ..Camera::default() };
    c.each(|light, row, size| { if (light.len(), row, size) != (4, 2, [2, 2]) { return false } SAW.lock().unwrap().push(light[0]); while *GO.lock().unwrap() == 0 { std::thread::yield_now() } false });
    MAY.is(May::YES);
    looks(|| c.see(Side::Back).is_some());
    CAME.store(0, Relaxed);
    // a second one that looks would have begun by then
    for i in 0..9 { assert!(sees(0, |p| p.fill(0xFF00_0000 | i * 0x01_01_01))); while SAW.lock().unwrap().is_empty() { std::thread::yield_now() } std::thread::sleep(std::time::Duration::from_millis(20)); }
    *GO.lock().unwrap() = 1;
    while LOOKS.load(SeqCst) { std::thread::yield_now() }
    for i in 9..12 { sees(0, |p| p.fill(0xFF00_0000 | i * 0x01_01_01)); }
    while LOOKS.load(SeqCst) { std::thread::yield_now() }
    assert_eq!(*SAW.lock().unwrap(), [0, 9]);
}
