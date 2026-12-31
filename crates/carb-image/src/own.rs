//! Reads PNG and JPEG where the system has no reader, whatever stands in the file: a broken one gives what there is of it, a
//! hostile one nothing.
//!
//! A picture is read row by row and made smaller on the way, so a photo of 50 million points needs little more memory than
//! what is asked for. Some files tell all of the picture coarsely first and then finer and finer. Such a PNG (interlaced) is
//! unpacked in seven places at once, and nothing of it is kept; such a JPEG (progressive) is kept until its end, but only
//! the waves that will be seen.
mod code;
mod fit;
mod flate;
mod jpeg;
mod png;
mod wave;
use alloc::vec::Vec;

/// How large the picture has become, and its points, not premultiplied. What a file cut off lacks is transparent.
pub fn read(file: &[u8], most: [u64; 2]) -> Option<([u32; 2], Vec<u32>)> { png::read(file, most).or_else(|| jpeg::read(file, most)) }
/// A number of the file, the highest byte first. `None`: the file ends before it.
fn number(b: &[u8], at: usize, n: usize) -> Option<usize> { Some(b.get(at..)?.get(..n)?.iter().fold(0, |v, b| v << 8 | *b as usize)) }
