use carb_web::Word::N;
carb_web::exports! {
    fn sense_felt(what: u32, x: f32, y: f32, z: f32) { super::felt(what, [x, y, z].map(|v| v as i32)) }
    fn sense_absent(what: u32) { super::absent(1 << what) }
}
pub fn open() {}
pub fn work(what: u32, on: bool) -> bool { carb_web::ask("sense", &[N(what), N(on as u32)]); on }
