//! Android reads the picture on a thread of Java and writes its points where Rust has made room for them.
#![allow(unsafe_code)]
use crate::{Job, whole};
use alloc::boxed::Box;
use carb_android::java::JBuffer;

/// SAFETY: the number `read` has given to Java, before `is`. One thread has it at a time, never the one that draws.
unsafe fn the<'a>(job: i64) -> &'a mut Job { unsafe { &mut *(job as *mut Job) } }

mod java {
    use super::*;
    carb_android::part! { "carb/image/Images"; java { fn begin(job: i64); } rust {
        // SAFETY, here and in `room`: Java has it only until `is`, and the job is not touched meanwhile
        file(e, job: i64) -> JBuffer { unsafe { let f = &mut the(job).file; e.buffer(f.as_mut_ptr(), f.len()) } }
        fit(_e, job: i64, w: i32, h: i32) -> i64 { let job = unsafe { the(job) }; if job.fit(w.max(0) as u32, h.max(0) as u32) { (job.size[0] as i64) << 32 | job.size[1] as i64 } else { 0 } }
        room(e, job: i64) -> JBuffer { unsafe { let px = &mut the(job).px; e.buffer(px.as_mut_ptr().cast(), px.len() * 4) } }
        is(_e, job: i64, ok: i32) -> () {
            // SAFETY: the box that was made in `read`; Java is done with it.
            let mut job = unsafe { Box::from_raw(job as *mut Job) };
            for p in &mut job.px { *p = whole(*p) }
            job.is(ok != 0);
            carb_android::news()
        }
    } }
}
pub use java::open;
pub fn read(job: Job) { java::begin(Box::into_raw(Box::new(job)) as i64); }
