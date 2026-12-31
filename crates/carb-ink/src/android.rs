mod java { carb_android::part! { "carb/ink/Nib"; java { fn begin(); } rust { is(_e, ms: i32, press: i32, turned: i32) -> () { crate::says(ms as u32, press as u8, turned != 0) } } } }
pub fn open() { java::open(); java::begin(); }
