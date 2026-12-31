//! Pages as a file ("PDF"): letters as text in a font of their own, shapes as outlines, pictures as points. Everything counts
//! in the points of the layout; one line at the head of each page says how large these are.
use crate::{font::{font, wide}, Pages, Size, UNIT};
use alloc::vec::Vec;
use carb::{Art, Drawing, Face, Grow, Paper, Rect, gather, whole};
use carb_image::{pack, packed};

/// What is written: text, and numbers with a space after them.
#[derive(Default)]
struct Said(Vec<u8>);
impl Said {
    fn s(&mut self, s: &str) -> &mut Said { self.0.add(s.as_bytes()); self }
    fn digits(&mut self, v: u32, least: u32) { if v > 9 || least > 1 { self.digits(v / 10, least.saturating_sub(1)) } self.0.add(b'0' + (v % 10) as u8); }
    fn n(&mut self, v: i32) -> &mut Said { if v < 0 { self.s("-"); } self.digits(v.unsigned_abs(), 1); self.s(" ") }
    fn all<const N: usize>(&mut self, v: [i32; N]) -> &mut Said { for v in v { self.n(v); } self }
    /// `v` of `of` parts, with four digits after the point.
    fn part(&mut self, v: i32, of: i32) -> &mut Said {
        let v = (v as i64 * 10_000).checked_div(of as i64).unwrap_or(0);
        if v < 0 { self.s("-"); }
        let v = v.unsigned_abs();
        self.digits((v / 10_000) as u32, 1);
        if !v.is_multiple_of(10_000) { self.s("."); self.digits((v % 10_000) as u32, 4) }
        self.s(" ")
    }
    fn hex(&mut self, v: u16) -> &mut Said { for i in [12, 8, 4, 0] { let d = (v >> i & 15) as u8; self.0.add(if d < 10 { b'0' + d } else { b'A' - 10 + d }); } self }
    /// Any text, in sixteenths.
    fn text(&mut self, t: &str) -> &mut Said { self.s("<FEFF"); for u in t.encode_utf16() { self.hex(u); } self.s(">") }
}
struct Letters { face: &'static Face, all: Vec<char> }
/// What each letter is, for whoever looks for it or copies it.
fn says(all: &[char]) -> Said {
    let mut says = Said::default();
    says.s("/CIDInit/ProcSet findresource begin 12 dict begin begincmap/CMapName/U def/CMapType 2 def 1 begincodespacerange<0000><FFFF>endcodespacerange\n");
    for (i, some) in all.chunks(100).enumerate() {
        says.n(some.len() as i32).s("beginbfchar\n");
        for (j, c) in some.iter().enumerate() { says.s("<").hex((i * 100 + j + 1) as u16).s("><"); for u in c.encode_utf16(&mut [0; 2]) { says.hex(*u); } says.s(">\n"); }
        says.s("endbfchar\n");
    }
    says.s("endcmap CMapName currentdict/CMap defineresource pop end end");
    says
}
/// 1/72 inch, of which the file counts everything, has so many of our points.
const TO: [i32; 2] = [72, UNIT];
const CATALOG: usize = 1;
const PAGES: usize = 2;
const NAME: usize = 3;
const HAS: usize = 4;
pub struct Pdf {
    file: Said, /** where each thing in it begins */ at: Vec<usize>, pages: Vec<usize>, fonts: Vec<Letters>, /** their numbers, and where in the file they are */ pictures: Vec<(u32, usize)>, through: Vec<u8>,
    // the page that is being written
    page: Said, size: Size, off: (i32, i32), color: u32, alpha: u8,
}
impl Pdf {
    pub fn new() -> Pdf {
        let mut p = Pdf { file: Said::default(), at: Vec::new(), pages: Vec::new(), fonts: Vec::new(), pictures: Vec::new(), through: Vec::new(), page: Said::default(), size: Size::A4, off: (0, 0), color: 0, alpha: 255 };
        // the bytes past 127 say to whoever passes it on that this is no text
        p.file.s("%PDF-1.7\n%\u{42f}\u{42f}\n");
        carb::fill(&mut p.at, [0; HAS + 1]);
        p
    }
    fn close(&mut self) {
        let page = core::mem::take(&mut self.page).0;
        if page.is_empty() { return }
        let has = self.stream("", &pack(&page));
        let n = self.begins();
        let s = self.size;
        self.file.s("<</Type/Page/Parent ").n(PAGES as i32).s("0 R/MediaBox[0 0 ").part(s.w * TO[0], TO[1]).part(s.h * TO[0], TO[1]).s("]/Resources ").n(HAS as i32).s("0 R/Contents ").n(has as i32).s("0 R>>");
        self.ends();
        self.pages.add(n);
    }
    /// The next thing of the file, and its number.
    fn begins(&mut self) -> usize { let n = self.at.len(); self.at.add(0); self.begin(n); n }
    fn begin(&mut self, n: usize) { let at = self.file.0.len(); if let Some(to) = self.at.get_mut(n) { *to = at } self.file.n(n as i32).s("0 obj\n"); }
    fn ends(&mut self) { self.file.s("\nendobj\n"); }
    /// `packed` as "zlib" does it.
    fn stream(&mut self, about: &str, packed: &[u8]) -> usize {
        let n = self.begins();
        self.file.s("<<").s(about).s("/Filter/FlateDecode/Length ").n(packed.len() as i32).s(">>stream\n");
        self.file.0.add(packed);
        self.file.s("\nendstream");
        self.ends();
        n
    }
    /// All of it. `name`: how the document is called.
    pub fn file(mut self, name: &str) -> Vec<u8> {
        self.close();
        let mut fonts = Vec::new();
        for l in core::mem::take(&mut self.fonts) { let n = self.font(l); fonts.add(n); }
        let refs = |f: &mut Said, name: &str, all: &mut dyn Iterator<Item = (usize, usize)>| for (name_of, n) in all { f.s(name).n(name_of as i32).n(n as i32).s("0 R"); };
        self.begin(HAS);
        self.file.s("<</Font<<");
        refs(&mut self.file, "/F", &mut fonts.iter().copied().enumerate());
        self.file.s(">>/XObject<<");
        refs(&mut self.file, "/P", &mut self.pictures.iter().map(|p| (p.0 as usize, p.1)));
        self.file.s(">>/ExtGState<<");
        for a in &self.through { self.file.s("/A").n(*a as i32).s("<</ca ").part(*a as i32, 255).s(">>"); }
        self.file.s(">>>>");
        self.ends();
        self.begin(NAME);
        self.file.s("<</Title").text(name).s(">>");
        self.ends();
        self.begin(PAGES);
        self.file.s("<</Type/Pages/Count ").n(self.pages.len() as i32).s("/Kids[");
        for n in &self.pages { self.file.n(*n as i32).s("0 R "); }
        self.file.s("]>>");
        self.ends();
        self.begin(CATALOG);
        self.file.s("<</Type/Catalog/Pages ").n(PAGES as i32).s("0 R>>");
        self.ends();
        let (table, many) = (self.file.0.len(), self.at.len());
        self.file.s("xref\n0 ").n(many as i32).s("\n0000000000 65535 f \n");
        for at in self.at.iter().skip(1) { self.file.digits(*at as u32, 10); self.file.s(" 00000 n \n"); }
        self.file.s("trailer\n<</Size ").n(many as i32).s("/Root ").n(CATALOG as i32).s("0 R/Info ").n(NAME as i32).s("0 R>>\nstartxref\n").n(table as i32).s("\n%%EOF\n");
        self.file.0
    }
    #[inline(never)]
    fn font(&mut self, l: Letters) -> usize {
        let (f, says) = (l.face, says(&l.all));
        let (says, file) = (self.stream("", &pack(&says.0)), self.stream("", &pack(&font(f, &l.all))));
        // a font that is there in part has six letters before its name, others for each
        let name = |s: &mut Said, i: usize| { s.s("/CARB"); for v in [i / 26, i] { s.0.add(b'A' + (v % 26) as u8); } s.s("+Text"); };
        let mark = self.fonts.len() + says;
        let about = self.begins();
        self.file.s("<</Type/FontDescriptor/FontName");
        name(&mut self.file, mark);
        self.file.s("/Flags 4/ItalicAngle 0/StemV 80/FontBBox[0 ").part(-f.desc as i32 * 1000, f.upem as i32).s("1000 ").part(f.asc as i32 * 1000, f.upem as i32).s("]/Ascent ").part(f.asc as i32 * 1000, f.upem as i32).s("/Descent ").part(-f.desc as i32 * 1000, f.upem as i32).s("/CapHeight 700/FontFile2 ").n(file as i32).s("0 R>>");
        self.ends();
        let kind = self.begins();
        self.file.s("<</Type/Font/Subtype/CIDFontType2/BaseFont");
        name(&mut self.file, mark);
        self.file.s("/CIDSystemInfo<</Registry(Adobe)/Ordering(Identity)/Supplement 0>>/CIDToGIDMap/Identity/FontDescriptor ").n(about as i32).s("0 R/W[1[");
        for c in &l.all { self.file.part(wide(f, *c) * 1000, f.upem as i32); }
        self.file.s("]]>>");
        self.ends();
        let n = self.begins();
        self.file.s("<</Type/Font/Subtype/Type0/BaseFont");
        name(&mut self.file, mark);
        self.file.s("/Encoding/Identity-H/DescendantFonts[").n(kind as i32).s("0 R]/ToUnicode ").n(says as i32).s("0 R>>");
        self.ends();
        n
    }
    /// The number a picture has in the file. Where it is finer than what a printer shows of it, 300 points to an inch, it gets
    /// smaller.
    fn drawn(&mut self, p: &Drawing, at: Rect) -> usize {
        if let Some((_, n)) = self.pictures.iter().find(|have| have.0 == p.id()) { return *n }
        let fine = |v: i32| (v * 25 / (UNIT / 12)).max(1);
        let smaller = (p.w() > fine(at.w) && p.h() > fine(at.h)).then(|| p.sized(fine(at.w), fine(at.h)));
        let p = smaller.as_ref().unwrap_or(p);
        let px = gather(p.px().iter().map(|p| whole(*p)));
        let about = |more: &str, many: i32| { let mut s = Said::default(); s.s("/Type/XObject/Subtype/Image/BitsPerComponent 8/Width ").n(p.w()).s("/Height ").n(p.h()).s("/DecodeParms<</Predictor 15/Colors ").n(many).s("/Columns ").n(p.w()).s(">>").s(more); s };
        let mut color = about("/ColorSpace/DeviceRGB", 3);
        if px.iter().any(|p| p >> 24 < 255) { let s = about("/ColorSpace/DeviceGray", 1); let n = self.stream(core::str::from_utf8(&s.0).unwrap_or(""), &packed(p.w(), &px, 3, 1)); color.s("/SMask ").n(n as i32).s("0 R"); }
        self.stream(core::str::from_utf8(&color.0).unwrap_or(""), &packed(p.w(), &px, 0, 3))
    }
    fn dye(&mut self, c: u32) {
        let [r, g, b, a] = c.to_le_bytes();
        if self.alpha != a { self.alpha = a; if !self.through.contains(&a) { self.through.add(a); } self.page.s("/A").n(a as i32).s("gs\n"); }
        if (self.color ^ c) << 8 != 0 { self.color = c; for v in [r, g, b] { self.page.part(v as i32, 255); } self.page.s("rg\n"); }
    }
    /// Seen only in `clip`, if it goes on past that.
    fn within(&mut self, clip: Rect, r: Rect, f: impl FnOnce(&mut Self)) {
        if r.meet(clip) == r { return f(self) }
        let was = (self.color, self.alpha);
        self.page.s("q ");
        self.rect(clip, "W n\n");
        f(self);
        self.page.s("Q\n");
        (self.color, self.alpha) = was
    }
    fn rect(&mut self, r: Rect, then: &str) { let (x, y) = self.off; self.page.all([r.x + x, r.y + y, r.w, r.h]).s("re ").s(then); }
    fn round(&mut self, r: Rect, radius: i32) {
        let d = radius.min(r.w / 2).min(r.h / 2).max(0);
        if d == 0 { return self.rect(r, "") }
        // so far from its corner a curve is pulled that it is a quarter of a circle
        let (e, (x, y)) = (d - (d as i64 * 565 >> 10) as i32, (r.x + self.off.0, r.y + self.off.1));
        let (r, b) = (x + r.w, y + r.h);
        let p = &mut self.page;
        p.all([x + d, y]).s("m ").all([r - d, y]).s("l ").all([r - e, y, r, y + e, r, y + d]).s("c ").all([r, b - d]).s("l ").all([r, b - e, r - e, b, r - d, b]).s("c ").all([x + d, b]).s("l ").all([x + e, b, x, b - e, x, b - d]).s("c ").all([x, y + d]).s("l ").all([x, y + e, x + e, y, x + d, y]).s("c h ");
    }
}
impl Pages for Pdf {
    fn page(&mut self, size: Size, part: Rect) {
        self.close();
        (self.size, self.off, self.color, self.alpha) = (size, (size.edges[3] - part.x, size.edges[0] - part.y), 0xff00_0000, 255);
        let p = &mut self.page;
        p.part(TO[0], TO[1]).s("0 0 ").part(-TO[0], TO[1]).s("0 ").part(size.h * TO[0], TO[1]).s("cm\n");
    }
}
impl Paper for Pdf {
    fn shape(&mut self, clip: Rect, r: Rect, radius: i32, ring: i32, color: u32) {
        let small = r.w.min(r.h);
        let r = if radius == 0 && ring == 0 { r.meet(clip) } else { r };
        // the paper itself is white
        if r.meet(clip).is_empty() || color >> 24 == 0 || color == !0 && r == clip { return }
        self.within(clip, r, |p| {
            p.dye(color);
            p.round(r, radius);
            if ring > 0 && ring * 2 < small { p.round(r.inset(ring), radius - ring); p.page.s("f*\n"); } else { p.page.s("f\n"); }
        })
    }
    fn text(&mut self, clip: Rect, face: &'static Face, px: i32, r: Rect, base: i32, t: &str, color: u32) {
        if r.meet(clip).is_empty() || color >> 24 == 0 { return }
        let i = self.fonts.iter().position(|l| core::ptr::eq(l.face, face)).unwrap_or_else(|| { self.fonts.add(Letters { face, all: Vec::new() }); self.fonts.len() - 1 });
        self.within(clip, r, |p| {
            p.dye(color);
            let (x, y) = p.off;
            p.page.s("BT/F").n(i as i32).n(px).s("Tf 1 0 0 -1 ").all([r.x + x, base + y]).s("Tm<");
            if let Some(l) = p.fonts.get_mut(i) { for c in t.chars() { let n = l.all.iter().position(|have| *have == c).unwrap_or_else(|| { l.all.add(c); l.all.len() - 1 }); p.page.hex(n as u16 + 1); } }
            p.page.s(">Tj ET\n");
        })
    }
    fn icon(&mut self, clip: Rect, i: &'static Art, r: Rect, color: u32) {
        if r.meet(clip).is_empty() || color >> 24 == 0 { return }
        self.within(clip, r, |p| {
            p.dye(color);
            let part = |v: i32, to: i32, of: i16| (v as i64 * to as i64).checked_div(of as i64).unwrap_or(0) as i32;
            let (page, (x, y)) = (&mut p.page, (r.x + p.off.0, r.y + p.off.1));
            for s in 0..i.shapes.len() {
                let (mut start, mut last, mut bent) = (None, [0; 2], None);
                i.walk(s, &mut |next| {
                    let (to, on) = next.map_or((start.unwrap_or(last), true), |(h, v, on)| ([x + part(h, r.w, i.size[0]), y + part(v, r.h, i.size[1])], on));
                    if !on { bent = Some(to); return }
                    // a curve of one point beside it, said as one of two
                    let third = |from: [i32; 2], b: [i32; 2]| [from[0] + (b[0] - from[0]) * 2 / 3, from[1] + (b[1] - from[1]) * 2 / 3];
                    if start.is_none() { start = Some(to); page.all(to).s("m "); }
                    else if let Some(b) = bent.take() { page.all(third(last, b)).all(third(to, b)).all(to).s("c "); }
                    else if next.is_some() { page.all(to).s("l "); }
                    last = to;
                    if next.is_none() { page.s("h "); start = None }
                });
                page.s("f\n");
            }
        })
    }
    fn picture(&mut self, clip: Rect, d: &Drawing, at: Rect, r: Rect, radius: i32) {
        if r.meet(clip).is_empty() || d.h() == 0 { return }
        let n = self.drawn(d, at);
        if !self.pictures.iter().any(|p| p.0 == d.id()) { self.pictures.add((d.id(), n)); }
        let was = self.alpha;
        if was != 255 { self.dye(self.color | 0xff00_0000) }
        self.within(clip, r, |p| {
            p.page.s("q ");
            p.round(r, radius);
            let (x, y) = p.off;
            // a picture is a square of one, and stands on its feet
            p.page.s("W n ").all([at.w, 0, 0, -at.h, at.x + x, at.y + at.h + y]).s("cm/P").n(d.id() as i32).s("Do Q\n");
        })
    }
}
/// A text that is copied out of the file is the one that is seen, letter by letter.
#[test]
fn a_letter_says_what_it_is() {
    let (all, mut p) = (Rect::new(0, 0, 6350, 8980), Pdf::new());
    p.page(Size::A4, all);
    let lines = ["Съешь же ещё", "этих, да выпей чаю \u{1f642}", "ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz 0123456789", "АБВГДЕЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ абвгдежзийклмнопрстуфхцчшщъыьэюя", "Съешь же ещё"];
    for t in lines { p.text(all, crate::tests::face(), 128, all, 100, t, 0xff00_0000) }
    let (page, says) = (std::str::from_utf8(&p.page.0).unwrap(), says(&p.fonts[0].all).0);
    let says = std::str::from_utf8(&says).unwrap();
    let hex = |s: &str| std::vec::Vec::from_iter(s.as_bytes().chunks(4).map(|c| u16::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap()));
    let of = |n: u16| { let l = says.lines().find_map(|l| l.strip_prefix(&std::format!("<{n:04X}><"))).unwrap(); std::string::String::from_utf16(&hex(l.trim_end_matches('>'))).unwrap() };
    let read = std::vec::Vec::from_iter(page.split("Tm<").skip(1).map(|l| hex(l.split('>').next().unwrap()).into_iter().map(of).collect::<std::string::String>()));
    assert_eq!(read, lines);
    // no more than a hundred in one list, or a reader passes the rest by
    assert!(p.fonts[0].all.len() > 100 && says.split("beginbfchar").skip(1).all(|l| l.lines().filter(|l| l.starts_with('<')).count() <= 100));
}
/// What goes on past the end of a page is cut there, whatever it is, and what is whole is drawn without that. After a cut the color is
/// again what it was: whoever reads the file goes back to it as well.
#[test]
fn what_does_not_fit_is_cut() {
    static SIGN: Art = carb::art!(24, "M4 18 20 18Q24 11 12 4Z");
    let app = crate::tests::page(0);
    let (all, red) = (Rect::new(0, 0, 6350, 8980), 0xff00_00ff);
    let whole = Rect::new(800, 800, 400, 400);
    for by in [(0, 0), (-1000, 0), (5300, 0), (0, -1000), (0, 8000)] {
        let r = Rect::new(whole.x + by.0, whole.y + by.1, whole.w, whole.h);
        let cut = r.meet(all) != r;
        assert!(cut == (by != (0, 0)) && !r.meet(all).is_empty());
        let draws: [&dyn Fn(&mut Pdf, Rect, u32); 4] = [&|p, r, c| p.shape(all, r, 40, 0, c), &|p, r, c| p.text(all, crate::tests::face(), 128, r, r.y + 100, "a", c), &|p, r, c| p.icon(all, &SIGN, r, c), &|p, r, _| p.picture(all, &app.photo, r, r, 0)];
        for (i, draw) in draws.iter().enumerate() {
            let mut p = Pdf::new();
            p.page(Size::A4, all);
            draws[0](&mut p, whole, red);
            let from = p.page.0.len();
            draw(&mut p, r, 0x80ff_0000);
            draws[0](&mut p, whole, red);
            let said = std::str::from_utf8(&p.page.0[from..]).unwrap();
            let edge = std::format!("q {} {} {} {} re W n", all.x + p.off.0, all.y + p.off.1, all.w, all.h);
            assert!(said.starts_with(&edge) == cut, "kind {i}, {by:?}: {said}");
            assert!(said.matches("q ").count() == said.matches("Q\n").count(), "kind {i}: {said}");
            // red is said anew only where nothing has brought it back
            assert!(said.matches("1 0 0 rg").count() == (!cut && i < 3) as usize, "kind {i}, {by:?}: {said}");
        }
    }
}
