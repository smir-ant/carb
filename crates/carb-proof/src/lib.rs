//! The app without a system: it plays `carb::proof::play` and says the number. No library, so the same program runs on every
//! ARM phone as it is, by two calls of the Linux kernel, and on a bare ARM processor that QEMU makes, with no kernel at all.
#![no_std]
#![cfg(target_os = "none")]
use carb::proof::{hex, play};
use carb_store::Start;
use core::{alloc::{GlobalAlloc, Layout}, arch::{asm, global_asm}, cell::UnsafeCell, ptr::null_mut, sync::atomic::{AtomicBool, Ordering::Relaxed}};

/// The one line of an app: `main!(start)`, where `start` makes the app.
#[macro_export]
macro_rules! main { ($start:path) => {
    #[unsafe(no_mangle)]
    extern "C" fn carb_begins(stack: usize) -> ! { $crate::run($start, stack == 0) }
} }
// A kernel gives a stack. Where there is none there is no kernel, and what it does is done here: numbers with a point and vectors
// are allowed, memory is said to be memory (else nothing may be read across a border of its words), and what goes wrong ends it.
global_asm!(r#"
    .section .text._start, "ax"
    .globl _start
_start:
    mov x0, sp
    cbnz x0, 1f
    mov x1, #(3 << 20)
    msr cpacr_el1, x1
    adrp x1, 3f
    add x1, x1, :lo12:3f
    msr vbar_el1, x1
    adrp x1, {memory}
    add x1, x1, :lo12:{memory}
    msr ttbr0_el1, x1
    mov x1, #0xff
    msr mair_el1, x1
    mov x1, #0x3519
    movk x1, #0x80, lsl #16
    msr tcr_el1, x1
    isb
    mrs x1, sctlr_el1
    mov x2, #0x1005
    orr x1, x1, x2
    bic x1, x1, #2
    msr sctlr_el1, x1
    isb
    mov x1, #0xc0000000
    mov sp, x1
1:  b carb_begins
    .balign 2048
3:  .rept 16
    .balign 128
    b {falls}
    .endr
    .bss
    .balign 64
carb_room:
    .zero {room}
"#, memory = sym MEMORY, falls = sym falls, room = const ROOM);
/// The second and the third gigabyte, where such a machine has its memory, each at its own address.
#[repr(align(4096))]
struct Pages(#[expect(dead_code, reason = "the processor reads it")] [u64; 512]);
static MEMORY: Pages = Pages({ let mut p = [0; 512]; p[1] = 1 << 30 | 0x701; p[2] = 2 << 30 | 0x701; p });
extern "C" fn falls() -> ! { BARE.store(true, Relaxed); say(b"a wrong address or a wrong command"); exit(4) }
static BARE: AtomicBool = AtomicBool::new(false);
pub fn run<H, S: Start<H>>(start: S, bare: bool) -> ! {
    BARE.store(bare, Relaxed);
    // nothing kept and one moment for ever: the same on every machine
    let hex = hex(play(&mut *start.window(|| Some(Default::default()), || 1 << 40)));
    say(&hex);
    exit(0)
}
/// What a bare processor asks of the machine that makes it.
/// SAFETY: `with` is what `what` wants.
unsafe fn ask(what: u64, with: *const u8) { unsafe { asm!("hlt #0xf000", inout("x0") what => _, in("x1") with) } }
fn say(b: &[u8]) {
    // SAFETY: SYS_WRITEC reads one byte.
    if BARE.load(Relaxed) { for b in b { unsafe { ask(3, b) } } return }
    // SAFETY: write(1, b, n) only reads the bytes.
    unsafe { asm!("svc 0", in("x8") 64, inout("x0") 1usize => _, in("x1") b.as_ptr(), in("x2") b.len()) }
}
fn exit(code: u64) -> ! {
    // SAFETY: SYS_EXIT reads two words, why and with what; and exit_group does not return.
    unsafe {
        if BARE.load(Relaxed) { ask(0x18, (&raw const *&[0x20026, code]).cast()) }
        asm!("svc 0", in("x8") 94, in("x0") code, options(noreturn))
    }
}
struct Says;
impl core::fmt::Write for Says { fn write_str(&mut self, s: &str) -> core::fmt::Result { say(s.as_bytes()); Ok(()) } }
#[panic_handler] fn panic(why: &core::panic::PanicInfo<'_>) -> ! { let _ = core::fmt::write(&mut Says, format_args!("{why}")); exit(3) }

/// Memory of its own: each block is a power of two long, and one that is given back goes to the next who wants as much. The
/// kernel gives a page when it is first written. Only the linker hears of the room: the compiler would ask for as much itself.
const ROOM: usize = 1 << 30;
unsafe extern "C" { static mut carb_room: u8; }
struct Arena(/** where the untouched begins, and for each length the block that came back last */ UnsafeCell<(usize, [*mut *mut u8; 64])>);
// SAFETY: one thread.
unsafe impl Sync for Arena {}
fn long(l: Layout) -> usize { l.size().max(l.align()).max(16).next_power_of_two() }
// SAFETY: a block is given to one at a time, and lies past all others; the first word of one that nobody has says which came
// back before it.
unsafe impl GlobalAlloc for Arena {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let ((top, back), long) = (unsafe { &mut *self.0.get() }, long(l));
        let last = &mut back[long.trailing_zeros() as usize];
        if !last.is_null() { let p = *last; *last = unsafe { *p }.cast(); return p.cast() }
        let at = top.next_multiple_of(long.min(64));
        if long > ROOM - at || l.align() > 64 { return null_mut() }
        *top = at + long;
        unsafe { (&raw mut carb_room).add(at) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        let last = unsafe { &mut (*self.0.get()).1[long(l).trailing_zeros() as usize] };
        unsafe { p.cast::<*mut u8>().write((*last).cast()) };
        *last = p.cast();
    }
}
#[global_allocator] static ARENA: Arena = Arena(UnsafeCell::new((0, [null_mut(); 64])));
