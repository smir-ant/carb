mod java {
    carb_android::part! { "carb/sense/Sense"; java { fn work(what: i32, on: i32); }
        rust { felt(_e, what: i32, x: f32, y: f32, z: f32) -> () { crate::felt(what as u32, [x, y, z].map(|v| v as i32)); carb_android::news() } } }
}
pub use java::open;
pub fn work(what: u32, on: bool) -> bool { let is = java::work(what as i32, on as i32) != 0; if !is { super::absent(1 << what) } is }
