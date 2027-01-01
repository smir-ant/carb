//! The browser reads the picture: `web.js` gets the file, and brings the job back whatever has come of it.
#![allow(unsafe_code)]
use crate::Job;
use alloc::boxed::Box;
use core::ptr::null;
carb_web::exports! {
    // SAFETY, here and below: what `read` has given, until `image_is`.
    fn image_fit(job: *mut Job, w: u32, h: u32) -> *const [u32; 2] { let job = unsafe { &mut *job }; if job.fit(w, h) { &job.size } else { null() } }
    fn image_room(job: *mut Job) -> *mut u32 { unsafe { &mut *job }.px.as_mut_ptr() }
    fn image_is(job: *mut Job, ok: i32) { unsafe { Box::from_raw(job) }.is(ok != 0) }
}
pub fn open() {}
pub fn read(mut job: Job) {
    let file = core::mem::take(&mut job.file);
    carb_web::give("image", &[carb_web::Word::N(Box::into_raw(Box::new(job)).expose_provenance() as u32)], file)
}
