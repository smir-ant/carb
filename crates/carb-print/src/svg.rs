//! Pages for a browser: each a drawing (SVG), whose text stays text in a font of its own.
use crate::{font::font, Pages, Size, UNIT};
use alloc::{string::String, vec::Vec};
use carb::{Art, Drawing, Face, Grow, Out, Paper, Rect};
use carb_image::png;

struct Letters { face: &'static Face, all: Vec<char> }
#[derive(Default)]
pub struct Svg { all: String, fonts: Vec<Letters>, /** those that are there already */ pictures: Vec<u32>, /** what has a number of its own */ cuts: u32, size: Option<Size> }
fn base64(to: &mut String, b: &[u8]) {
    for c in b.chunks(3) {
        let v = (0..3).fold(0u32, |v, i| v << 8 | c.get(i).copied().unwrap_or(0) as u32);
        for i in 0..4 { let of = match (v >> (18 - 6 * i) & 63) as u8 { n @ 0..26 => b'A' + n, n @ 26..52 => b'a' - 26 + n, n @ 52..62 => n - 52 + b'0', 62 => b'+', _ => b'/' }; to.add(if i > c.len() { '=' } else { of as char }); }
    }
}
impl Svg {
    pub fn new() -> Svg { Svg::default() }
    fn s(&mut self, s: &str) -> &mut Svg { self.all.add(s); self }
    /// ` name="v"`, one after another.
    fn at<const N: usize>(&mut self, all: [(&str, i32); N]) -> &mut Svg {
        for (name, v) in all { self.s(" ").s(name).s("=\""); if v < 0 { self.s("-"); } Out(&mut self.all).num(v.unsigned_abs()); self.s("\""); }
        self
    }
    fn dye(&mut self, name: &str, c: u32) -> &mut Svg {
        let [r, g, b, a] = c.to_le_bytes();
        self.s(" ").s(name).s("=\"#");
        for v in [r, g, b, a] { Out(&mut self.all).hex(v); }
        self.s("\"")
    }
    /// Seen only in `clip`, if it goes on past that.
    fn within(&mut self, clip: Rect, r: Rect, f: impl FnOnce(&mut Self)) {
        if r.meet(clip) == r { return f(self) }
        let c = clip.meet(r);
        self.s("<svg").at([("x", c.x), ("y", c.y), ("width", c.w), ("height", c.h)]).s(" viewBox=\"");
        for v in [c.x, c.y, c.w, c.h] { if v < 0 { self.s("-"); } Out(&mut self.all).num(v.unsigned_abs()).str(" "); }
        self.s("\">");
        f(self);
        self.s("</svg>");
    }
    fn close(&mut self) { if self.size.is_some() { self.s("</g></svg>\n"); } }
    /// All of it: what the page of the browser takes in as it is.
    pub fn file(mut self, _: &str) -> String {
        self.close();
        self.s("<style>");
        for (i, l) in core::mem::take(&mut self.fonts).iter().enumerate() {
            self.s("@font-face{font-family:paper");
            Out(&mut self.all).num(i as u32);
            self.s(";src:url(data:font/ttf;base64,");
            base64(&mut self.all, &font(l.face, &l.all));
            self.s(")}");
        }
        self.s("</style>");
        self.all
    }
}
impl Pages for Svg {
    fn page(&mut self, size: Size, part: Rect) {
        self.close();
        self.size = Some(size);
        self.s("<svg viewBox=\"0 0 ");
        Out(&mut self.all).num(size.w as u32).str(" ").num(size.h as u32);
        // as large as the paper: the browser knows inches
        self.s("\" style=\"width:calc(1in*");
        Out(&mut self.all).num(size.w as u32).str("/").num(UNIT as u32).str(");height:calc(1in*").num(size.h as u32).str("/").num(UNIT as u32);
        self.s(")\"><g transform=\"translate(");
        for (v, end) in [(size.edges[3] - part.x, " "), (size.edges[0] - part.y, ")\">")] { if v < 0 { self.s("-"); } Out(&mut self.all).num(v.unsigned_abs()).str(end); }
    }
}
impl Paper for Svg {
    fn shape(&mut self, clip: Rect, r: Rect, radius: i32, ring: i32, color: u32) {
        let small = r.w.min(r.h);
        let r = if radius == 0 && ring == 0 { r.meet(clip) } else { r };
        if r.meet(clip).is_empty() || color >> 24 == 0 || color == !0 && r == clip { return }
        self.within(clip, r, |p| {
            // a line lies half on each side of where it goes
            let ring = if ring * 2 < small { ring } else { 0 };
            let radius = radius.min(small / 2);
            p.s("<rect");
            p.at([("x", r.x * 2 + ring), ("y", r.y * 2 + ring), ("width", r.w * 2 - ring * 2), ("height", r.h * 2 - ring * 2), ("rx", (radius * 2 - ring).max(0))]);
            if ring > 0 { p.s(" fill=\"none\"").dye("stroke", color).at([("stroke-width", ring * 2)]); } else { p.dye("fill", color); }
            p.s(" transform=\"scale(.5)\"/>");
        })
    }
    fn text(&mut self, clip: Rect, face: &'static Face, px: i32, r: Rect, base: i32, t: &str, color: u32) {
        if r.meet(clip).is_empty() || color >> 24 == 0 { return }
        let i = self.fonts.iter().position(|l| core::ptr::eq(l.face, face)).unwrap_or_else(|| { self.fonts.add(Letters { face, all: Vec::new() }); self.fonts.len() - 1 });
        self.within(clip, r, |p| {
            p.s("<text").at([("x", r.x), ("y", base), ("font-size", px)]).dye("fill", color).s(" font-family=\"paper");
            Out(&mut p.all).num(i as u32);
            p.s("\">");
            for c in t.chars() {
                if let Some(l) = p.fonts.get_mut(i) && !l.all.contains(&c) { l.all.add(c); }
                match c { '&' => { p.s("&amp;"); } '<' => { p.s("&lt;"); } c => { p.all.add(c); } }
            }
            p.s("</text>");
        })
    }
    fn icon(&mut self, clip: Rect, i: &'static Art, r: Rect, color: u32) {
        if r.meet(clip).is_empty() || color >> 24 == 0 { return }
        self.within(clip, r, |p| {
            p.s("<path").dye("fill", color).s(" d=\"");
            for s in 0..i.shapes.len() { i.path(s, r, &mut Out(&mut p.all)) }
            p.s("\"/>");
        })
    }
    fn picture(&mut self, clip: Rect, d: &Drawing, at: Rect, r: Rect, radius: i32) {
        if r.meet(clip).is_empty() || d.h() == 0 { return }
        let (first, n) = (!self.pictures.contains(&d.id()), self.cuts);
        self.cuts += 1;
        self.within(clip, r, |p| {
            p.s("<clipPath id=\"cut");
            Out(&mut p.all).num(n);
            p.s("\"><rect").at([("x", r.x), ("y", r.y), ("width", r.w), ("height", r.h), ("rx", radius.min(r.w / 2).min(r.h / 2))]).s("/></clipPath><g clip-path=\"url(#cut");
            Out(&mut p.all).num(n);
            p.s(")\">");
            // it is there once, as a square of one, and shown wherever it is wanted
            if first {
                p.pictures.add(d.id());
                p.s("<defs><image id=\"drawn");
                Out(&mut p.all).num(d.id());
                p.s("\" width=\"1\" height=\"1\" preserveAspectRatio=\"none\" href=\"data:image/png;base64,");
                base64(&mut p.all, &png(d));
                p.s("\"/></defs>");
            }
            p.s("<use href=\"#drawn");
            Out(&mut p.all).num(d.id());
            p.s("\" transform=\"matrix(");
            for (v, end) in [(at.w, " 0 0 "), (at.h, " "), (at.x, " "), (at.y, ")\"/></g>")] { if v < 0 { p.s("-"); } Out(&mut p.all).num(v.unsigned_abs()).str(end); }
        })
    }
}
/// Each thing as the browser is told of it.
#[test]
fn a_page_is_a_drawing() {
    static SIGN: Art = carb::art!(24, "M0 0 24 0 12 24Z");
    let (all, look) = (Rect::new(0, 0, 5442, 8072), crate::tests::look());
    let is = |f: &dyn Fn(&mut Svg)| { let mut p = Svg::new(); f(&mut p); p.all };
    assert_eq!(is(&|p| p.shape(all, Rect::new(8, 16, 80, 40), 10, 0, 0x8033_2211)), "<rect x=\"16\" y=\"32\" width=\"160\" height=\"80\" rx=\"20\" fill=\"#11223380\" transform=\"scale(.5)\"/>");
    assert_eq!(is(&|p| p.shape(all, Rect::new(8, 16, 80, 40), 10, 3, 0xff33_2211)), "<rect x=\"19\" y=\"35\" width=\"154\" height=\"74\" rx=\"17\" fill=\"none\" stroke=\"#112233FF\" stroke-width=\"6\" transform=\"scale(.5)\"/>");
    assert_eq!(is(&|p| p.icon(all, &SIGN, Rect::new(100, 200, 48, 48), 0xff00_0000)), "<path fill=\"#000000FF\" d=\"M100 200L148 200L124 248Z\"/>");
    assert_eq!(is(&|p| p.text(all, look.text, 128, Rect::new(5, -7, 900, 160), 120, "a<b> & \"c\"", 0xff00_0000)), "<svg x=\"5\" y=\"0\" width=\"900\" height=\"153\" viewBox=\"5 0 900 153 \"><text x=\"5\" y=\"120\" font-size=\"128\" fill=\"#000000FF\" font-family=\"paper0\">a&lt;b> &amp; \"c\"</text></svg>");
    assert_eq!(is(&|p| { p.shape(all, all, 0, 0, !0); p.shape(all, Rect::new(0, 9000, 9, 9), 0, 0, 0xff00_0000); p.text(all, look.text, 9, all, 9, "a", 0x00ff_ffff) }), "", "nobody sees white on white, what is off the page, and what is not there");
    // a picture that is shown twice is there once
    let d = Drawing::new(look, false, 4, 2, |r, c| c.fill(r, carb::Role::Gold));
    let two = is(&|p| for y in [0, 500] { p.picture(all, &d, Rect::new(0, y, 400, 200), Rect::new(0, y, 400, 200), 16) });
    let mut file = String::new();
    base64(&mut file, &png(&d));
    assert!(two.matches(&file).count() == 1 && two.matches("<use href=\"#drawn").count() == 2 && two.contains("<rect x=\"0\" y=\"500\" width=\"400\" height=\"200\" rx=\"16\"/></clipPath><g clip-path=\"url(#cut1)\">") && two.ends_with("matrix(400 0 0 200 0 500)\"/></g>"), "{two}");
}
#[test]
fn letters_go_over_as_a_browser_reads_them() {
    let said = |b: &[u8]| { let mut s = String::new(); base64(&mut s, b); s };
    assert_eq!(["", "f", "fo", "foo", "foob"].map(|s| said(s.as_bytes())), ["", "Zg==", "Zm8=", "Zm9v", "Zm9vYg=="]);
    let all: Vec<u8> = (0..16u32).flat_map(|i| (0..4).fold(0, |v, j| v << 6 | (i * 4 + j)).to_be_bytes()[1..].to_vec()).collect();
    assert_eq!(said(&all), "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/");
}
