//! WASAPI: the line to the device that the person has chosen, for what sounds and, in `carb-mic`, for what hears.
#![allow(unsafe_code)]
use alloc::vec::Vec;
use carb_windows::{Path, find, objects, rt::{self, Id, Object, Ptr}};
use core::{mem::transmute, ptr::null_mut};

objects! {
    Devices(0xa95664d2, 0x9614, 0x4f35, [0xa7, 0x46, 0xde, 0x8d, 0xb6, 0x36, 0x17, 0xe6]) { 4 first(flow: u32, role: u32) -> Device; }
    Device(0xd666063f, 0x1587, 0x4e43, [0x81, 0xf1, 0xb9, 0x48, 0xe8, 0x07, 0x36, 0x3f]) { 3 activate(id: &'static Id, how: u32, with: i64) -> Client; 5 name() -> Path; }
    Client(0x1cb9ad4c, 0xdbfa, 0x4c32, [0xb1, 0x78, 0xc2, 0xf5, 0x68, 0xa7, 0x03, 0xb2]) {
        3 begin(share: u32, flags: u32, room: i64, period: i64, form: i64, session: i64); 4 room() -> u32; 6 waits() -> u32; 8 form() -> i64;
        10 start(); 11 stop(); 12 reset(); 13 wakes(event: i64);
    }
}
static DEVICES: Id = Id(0xbcde0395, 0xe52f, 0x467c, [0x8e, 0x3d, 0xc4, 0x57, 0x92, 0x91, 0x69, 0x2e]);
#[link(name = "kernel32", kind = "raw-dylib")] unsafe extern "system" {
    safe fn SetThreadPriority(thread: isize, how: i32) -> i32;
    fn CreateEventW(may: Ptr, by_hand: i32, on: i32, name: *const u16) -> Ptr;
    fn WaitForSingleObject(h: Ptr, ms: u32) -> u32;
    fn CloseHandle(h: Ptr) -> i32;
}
/// The work that comes before that of all usual programs, as the system calls it.
const HURRY: [u16; 10] = { let (s, mut w, mut i) = (b"Pro Audio", [0; 10], 0); while i < s.len() { w[i] = s[i] as u16; i += 1 } w };
#[repr(C)] struct Form { kind: u16, sides: u16, rate: u32, a_second: u32, a_frame: u16, bits: u16, more: u16 }
struct Event(Ptr);
impl Drop for Event { fn drop(&mut self) { unsafe { CloseHandle(self.0) }; } }

/// What this thread does comes before the work of others.
pub fn before_others<T>(work: impl FnOnce() -> T) -> T {
    // where the system does not know such work: at least above everything that is not in a hurry; the number is this thread
    SetThreadPriority(-2, 15);
    let of = |name| find("avrt.dll", name);
    // SAFETY: that is what these two are: they get a string with its end, and what came back for it.
    let task = of(c"AvSetMmThreadCharacteristicsW").map(|f| unsafe { transmute::<Ptr, unsafe extern "system" fn(*const u16, *mut u32) -> Ptr>(f)(HURRY.as_ptr(), &mut 0) });
    let done = work();
    if let (Some(t), Some(f)) = (task, of(c"AvRevertMmThreadCharacteristics")) { unsafe { transmute::<Ptr, unsafe extern "system" fn(Ptr) -> i32>(f)(t) }; }
    done
}
/// The one for programs that say nothing of themselves. `flow`: 0 sounds, 1 hears.
fn first(flow: u32) -> Option<Device> { rt::create::<Devices>(&DEVICES)?.first(flow, 0) }
/// Open, and it stands still until `client.start`; let go of in this order.
pub struct Line { pub client: Client, wakes: Event, /** frames in a second */ pub rate: u32, /** frames that wait at most */ pub room: u32, flow: u32, pub(crate) name: Vec<u16> }
// SAFETY: objects that may be called on any thread, and an event.
unsafe impl Send for Line {}
impl Line {
    /// Numbers of 16 bit, so many for a frame; `rate` 0: that of the device. The system brings them to what the device has.
    pub fn new(flow: u32, sides: u16, rate: u32) -> Option<Line> {
        let d = first(flow)?;
        let client = d.activate(&Client::ID, 1, 0)?;
        // SAFETY: the form in which the device mixes, ours to free.
        let rate = if rate > 0 { rate } else { unsafe { let p = client.form()? as *mut Form; let r = (*p).rate; rt::free(p.cast()); r } };
        let f = Form { kind: 1, sides, rate, a_second: rate * 2 * sides as u32, a_frame: 2 * sides, bits: 16, more: 0 };
        const FLAGS: u32 = 0x8000_0000 | 0x0800_0000 | 0x0004_0000;
        client.begin(0, FLAGS | if cfg!(test) { 0x0008_0000 } else { 0 }, 0, 0, &raw const f as i64, 0)?;
        let wakes = Event(unsafe { CreateEventW(null_mut(), 0, 0, null_mut()) });
        client.wakes(wakes.0 as i64)?;
        Some(Line { room: client.room()?, client, wakes, rate, flow, name: d.name()?.0 })
    }
    /// The person has not chosen another one.
    pub fn is_first(&self) -> bool { first(self.flow).and_then(|d| d.name()).is_some_and(|n| n.0 == self.name) }
    /// Until the device takes or has something; `false`: it has said nothing for a second, and is gone.
    pub fn waits(&self) -> bool {
        // SAFETY: an event of our own.
        unsafe { WaitForSingleObject(self.wakes.0, 1000) == 0 }
    }
}
