//! Linux has no reader of its own that is always there: this is ours, on a thread.
use crate::{Job, own};
use alloc::boxed::Box;
use carb_linux::{aside, news};

pub fn open() {}
pub fn read(mut job: Job) {
    aside(Box::new(move || {
        let ok = own::read(&job.file, job.most).map(|(size, px)| (job.size, job.px) = (size, px)).is_some();
        job.is(ok);
        news();
    }));
}
