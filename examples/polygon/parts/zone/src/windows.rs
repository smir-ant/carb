pub const CAN: bool = true;
/// `DYNAMIC_TIME_ZONE_INFORMATION`: what lies between is of no use here.
#[repr(C)]
struct Info { bias: i32, standard: [u16; 42], daylight: [u16; 42], key: [u16; 128], off: u8 }
#[link(name = "kernel32", kind = "raw-dylib")]
unsafe extern "system" { fn GetDynamicTimeZoneInformation(info: *mut Info) -> u32; }
pub fn open() {
    let mut i = Info { bias: 0, standard: [0; 42], daylight: [0; 42], key: [0; 128], off: 0 };
    // SAFETY: it writes one of these, and this is one.
    if unsafe { GetDynamicTimeZoneInformation(&mut i) } == u32::MAX { return }
    crate::SAID.put(carb::utf16(&mut i.key.into_iter().take_while(|c| *c != 0)));
    carb_windows::news()
}
