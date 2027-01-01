carb_web::exports! { fn ink_is(ms: u32, press: u32, turned: u32) { super::says(ms, press as u8, turned != 0) } }
pub fn open() {}
