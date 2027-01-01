//! The picture of an app is one file, `icon.svg` beside its `Cargo.toml`. Here every system gets it in the way it wants it:
//! Android the ground and what lies on it, for a launcher cuts the ground by a form of its own; a browser the picture itself,
//! Windows points in several sizes, both with round corners. A program for Linux brings the picture along (`carb_linux::icon`). And
//! the bar of a phone, which knows one colour, gets how much of it is where.
use crate::{App, Error, pack, text};
use carb::{Art, Drawing, Out, Rect, art::Reader, whole};

/// A file read as an app reads it (`carb::art!`), and the colour of its ground: of what fills all of it.
pub fn read(name: &str, svg: &str, round: bool) -> Result<(Art, Option<[u8; 4]>), Error> {
    let [p, c, s] = Reader::read(svg, round, &mut [], &mut [], &mut []).n;
    let (mut points, mut to, mut ends, mut shapes) = (vec![(0.0, 0.0, false); p], vec![(0, 0); p], vec![0; c], vec![([0; 4], 0); s]);
    let r = Reader::read(svg, round, &mut points, &mut ends, &mut shapes);
    if let Some((why, at)) = r.bad { return Err(Error::Failed(format!("{name}:{}: {why}", 1 + svg.as_bytes().iter().take(at).filter(|b| **b == b'\n').count()))) }
    let (size, ground) = (r.whole(&mut to), r.ground);
    // the tool ends soon after
    Ok((Art { size, points: to.leak(), ends: ends.leak(), shapes: shapes.leak() }, ground))
}
/// With round corners, or as it was drawn.
pub fn of(app: &App, round: bool) -> Result<(&'static Art, Option<[u8; 4]>), Error> {
    let file = app.dir.join("icon.svg");
    if !file.is_file() { return Err(Error::Failed(format!("{}: the app has no picture: it is to be `icon.svg` beside its `Cargo.toml`, as another app here has it", app.name))) }
    let (a, ground) = read(&file.display().to_string(), &text(&file)?, round)?;
    if a.size[0] != a.size[1] { return Err(Error::Failed(format!("{}: the picture of an app is to be as wide as it is high", file.display()))) }
    Ok((Box::leak(Box::new(a)), ground))
}
/// Of the picture a launcher shows two thirds at the most, and the rest when it moves it: so there is as much around it again.
pub fn android(app: &App) -> Result<String, Error> {
    let (a, ground) = of(app, false)?;
    let colour = |[r, g, b, a]: [u8; 4]| format!("#{a:02x}{r:02x}{g:02x}{b:02x}");
    let (mut paths, one) = (String::new(), i32::from(a.size[0]));
    for (i, (c, _)) in a.shapes.iter().enumerate().skip(ground.is_some().into()) {
        paths += &format!("<path android:fillColor=\"{}\" android:pathData=\"", colour(*c));
        a.path(i, Rect::new(one, one, 4 * one, 4 * one), &mut Out(&mut paths));
        paths += "\"/>";
    }
    let all = 6 * one;
    Ok(format!("<adaptive-icon xmlns:android=\"http://schemas.android.com/apk/res/android\"><background><color android:color=\"{}\"/></background><foreground>\
        <vector android:width=\"108dp\" android:height=\"108dp\" android:viewportWidth=\"{all}\" android:viewportHeight=\"{all}\">{paths}</vector></foreground></adaptive-icon>", colour(ground.unwrap_or([255; 4]))))
}
/// As an address that holds it.
pub fn web(app: &App) -> Result<String, Error> {
    let mut s = String::new();
    of(app, true)?.0.svg(&mut Out(&mut s));
    Ok(format!("data:image/svg+xml,{}", s.replace('"', "'").replace('%', "%25").replace('#', "%23")))
}
/// How many points the sign has across: as many as the sharpest screens show of it.
pub const SIGN: usize = 96;
/// The sign of the app in the bar of a phone. The system asks only how much there is at each point, and paints it by itself: so
/// there is as much as the picture differs there from its ground, and what is drawn in another colour is still seen in it. All
/// around stays a twelfth, as the system has it. And the colour the system may put behind it.
pub fn sign(app: &App) -> Result<(Vec<u8>, String), Error> {
    let (a, ground) = of(app, false)?;
    let [r, g, b, _] = ground.unwrap_or(a.shapes[0].0);
    Ok((png(SIGN, &differs(a, ground).map(|v| u32::from(v) << 24 | 0xff_ffff).collect::<Vec<_>>())?, format!("#{r:02x}{g:02x}{b:02x}")))
}
/// How much of each point of the sign there is, of 255.
pub fn differs(a: &'static Art, ground: Option<[u8; 4]>) -> impl Iterator<Item = u8> {
    // a launcher puts white behind a picture that has no ground
    let ground = ground.unwrap_or([255; 4]);
    let at = |side: usize| {
        let d = Drawing::art(a, side as i32, side as i32);
        let far = |p: &u32| { let p = p.to_le_bytes(); (0..3).map(|i| (u32::from(p[i]) + u32::from(ground[i]) * u32::from(255 - p[3]) / 255).abs_diff(u32::from(ground[i]))).max().unwrap_or(0) };
        let mut all: Vec<u32> = d.px().iter().map(far).collect();
        // white on nothing: what there is of it
        if all.iter().all(|v| *v == 0) { all = d.px().iter().map(|p| p >> 24).collect() }
        let most = all.iter().copied().max().unwrap_or(0).max(1);
        for v in &mut all { *v = (*v * 255 + most / 2) / most }
        // from where to where there is something of it
        let (mut from, mut to) = ([side; 2], [0; 2]);
        for (i, _) in all.iter().enumerate().filter(|(_, v)| **v >= 128) { for (k, at) in [i % side, i / side].into_iter().enumerate() { from[k] = from[k].min(at); to[k] = to[k].max(at + 1) } }
        (all, from, to)
    };
    let wide = |[from, to]: [[usize; 2]; 2]| (0..2).map(|k| to[k].saturating_sub(from[k])).max().unwrap_or(0).max(1);
    let (_, from, to) = at(256);
    let side = (256 * (SIGN - SIGN / 6) / wide([from, to])).min(2048);
    let (all, from, to) = at(side);
    let start = [0, 1].map(|k| (from[k] + to[k]) as i32 / 2 - SIGN as i32 / 2);
    (0..SIGN * SIGN).map(move |i| {
        let [x, y] = [start[0] + (i % SIGN) as i32, start[1] + (i / SIGN) as i32];
        if (0..side as i32).contains(&x) && (0..side as i32).contains(&y) { all[y as usize * side + x as usize] as u8 } else { 0 }
    })
}
/// How many points an icon of Windows has across: small and large on screens of every kind, and in a folder that shows its
/// files large. Another size it makes out of the next one.
pub const SIZES: [u8; 8] = [16, 20, 24, 32, 40, 48, 64, 0];
/// A file with resources, as the linker takes it: the icon has the number 1.
pub fn windows(app: &App) -> Result<Vec<u8>, Error> {
    let a = of(app, true)?.0;
    let mut out = Vec::new();
    // of what kind, by what number; the first one is empty and says what file this is
    let mut one = |kind: u16, n: u16, b: &[u8]| {
        for v in [b.len() as u32, 32, 0xffff | u32::from(kind) << 16, 0xffff | u32::from(n) << 16, 0, if kind == 0 { 0 } else { 0x1010 }, 0, 0] { out.extend(v.to_le_bytes()) }
        out.extend(b);
        out.resize(out.len().next_multiple_of(4), 0);
    };
    one(0, 0, &[]);
    let mut group: Vec<u8> = [0, 1, SIZES.len() as u16].into_iter().flat_map(u16::to_le_bytes).collect();
    for (n, side) in (1..).zip(SIZES) {
        let px = if side == 0 { 256 } else { i32::from(side) };
        let b = png(px as usize, &Drawing::art(a, px, px).px().iter().map(|p| whole(*p)).collect::<Vec<_>>())?;
        one(3, n, &b);
        group.extend([side, side, 0, 0, 1, 0, 32, 0]);
        group.extend((b.len() as u32).to_le_bytes());
        group.extend(n.to_le_bytes());
    }
    one(14, 1, &group);
    Ok(out)
}
/// A picture as others read it. One with few colours has a list of them, and a byte for each point.
pub fn png(wide: usize, px: &[u32]) -> Result<Vec<u8>, Error> {
    let mut colours = px.to_vec();
    // those through which something is seen come first: only of these the file says how much
    colours.sort_by_key(|c| (c >> 24, *c));
    colours.dedup();
    let few = colours.len() <= 256;
    let mut rows = Vec::new();
    for row in px.chunks(wide) {
        rows.push(0);
        for p in row { if few { rows.push(colours.iter().position(|c| c == p).unwrap_or(0) as u8) } else { rows.extend(p.to_le_bytes()) } }
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut part = |name: &[u8; 4], b: &[u8]| {
        out.extend((b.len() as u32).to_be_bytes());
        let all = [name, b].concat();
        out.extend(&all);
        out.extend(pack::crc32(&all).to_be_bytes());
    };
    part(b"IHDR", &[&(wide as u32).to_be_bytes()[..], &((px.len() / wide) as u32).to_be_bytes(), &[8, if few { 3 } else { 6 }, 0, 0, 0]].concat());
    if few {
        part(b"PLTE", &colours.iter().flat_map(|c| c.to_le_bytes().into_iter().take(3)).collect::<Vec<_>>());
        part(b"tRNS", &colours.iter().map(|c| (c >> 24) as u8).filter(|a| *a != 255).collect::<Vec<_>>());
    }
    part(b"IDAT", &pack::zlib("the icon", &rows).map_err(Error::Failed)?);
    part(b"IEND", &[]);
    Ok(out)
}
/// Whoever draws a picture hears where it has what carb does not draw: it is never shown otherwise than it was drawn.
#[test]
fn what_is_not_understood_is_said() {
    let says = |body: &str| match read("a.svg", &format!("<svg viewBox='0 0 8 8'>\n{body}\n</svg>"), false) { Ok(_) => "nothing".into(), Err(e) => e.to_string() };
    for (body, want) in [
        ("<rect width='8' height='8' fill='#f00'/>", "nothing"), ("<rect width='8' height='8' stroke='none' fill='#f00'/>", "nothing"),
        ("\n<path d='M0 0h8v8z' stroke='#000'/>", "a.svg:3: this SVG has what is not a filled shape"), ("<path d='M0 0h8v8z' style='fill:red'/>", "not a filled shape"), ("<g transform='scale(2)'><path d='M0 0h8v8z'/></g>", "not a filled shape"),
        ("<line x1='0' x2='8'/>", "a tag that is no shape"), ("<use href='#a'/>", "a tag that is no shape"), ("<text>a</text>", "a tag that is no shape"), ("<defs><linearGradient id='a'/></defs><path d='M0 0h8v8z'/>", "more than a cut by the size"),
        ("<path d='M0 0h8v8z' fill='url(#a)'/>", "a colour in this SVG"), ("<path d='M0 0h8v8z' fill='red'/>", "a colour in this SVG"), ("<path d='M0 0h8v8z' fill='#12345'/>", "a colour in this SVG"), ("<path d='M0 0h8v8z' fill='#1234567z'/>", "a colour in this SVG"),
        ("<path d='M0 0h8v8zW3'/>", "is not to be understood"), ("<path d='M0 0h8v8q1 2'/>", "is not to be understood"), ("<path d='0 0h8'/>", "is not to be understood"), ("<path d='M0 0A4 2 30 0 1 8 8z'/>", "an ellipse that is turned"),
        ("<rect width='50%' height='8'/>", "not a plain number"), ("<path d='M0 0h8'/>", "there is no shape"), ("", "there is no shape"),
        ("<g><g><g><g><g><g><g><g><g></g></g></g></g></g></g></g></g></g>", "groups in groups"),
    ] { let said = says(body); assert!(said.contains(want), "{body}: {said}") }
    for (svg, want) in [("<svg><path d='M0 0h8v8z'/></svg>", "how large it is"), ("<html></html>", "is no SVG"), ("", "there is no shape"), ("<svg viewBox='0 0 8", "how large it is")] {
        let said = read("a.svg", svg, false).err().map(|e| e.to_string()).unwrap_or_default();
        assert!(said.contains(want), "{svg}: {said}")
    }
}
/// What lies on the ground is the sign, as large as there is room for it, and a hole in it stays one.
#[test]
fn a_sign_is_what_differs_from_the_ground() {
    let sign = |body: &str| { let (a, ground) = read("a.svg", &format!("<svg viewBox='0 0 72 72'>{body}</svg>"), false).expect("a picture"); differs(Box::leak(Box::new(a)), ground).collect::<Vec<_>>() };
    let at = |s: &[u8], x: usize, y: usize| s[y * SIGN + x];
    let ground = "<path fill='#2f5d50' d='M0 0h72v72H0z'/>";
    let s = sign(&format!("{ground}<path fill='#fff' d='M10 30h12v12H10z'/>"));
    assert!(s.iter().filter(|v| **v == 255).count() >= 78 * 78 && [at(&s, 48, 48), at(&s, 10, 10), at(&s, 85, 85), at(&s, 6, 48), at(&s, 89, 48)] == [255, 255, 255, 0, 0], "a small square in a corner fills the sign");
    // a disc and in it a square of the colour of the ground, and one of a third colour
    let s = sign(&format!("{ground}<circle fill='#fff' cx='36' cy='36' r='20'/><path fill='#2f5d50' d='M24 32h8v8h-8z'/><path fill='#97aea7' d='M40 32h8v8h-8z'/>"));
    assert!([at(&s, 48, 48), at(&s, 32, 48), at(&s, 1, 1)] == [255, 0, 0] && (100..156).contains(&at(&s, 64, 48)), "{:?}", [at(&s, 48, 48), at(&s, 32, 48), at(&s, 64, 48)]);
    for body in ["<path fill='#fff' d='M10 30h12v12H10z'/>", "<path fill='#e6780a' d='M10 30h12v12H10z'/>", ground] { assert_eq!(at(&sign(body), 48, 48), 255, "{body}") }
}
/// The largest number of points comes through, and what is all of the picture is known for its ground.
#[test]
fn a_picture_may_be_large() {
    let dots: String = (0..4000).map(|i| format!("M{} {}h1v1h-1z", i % 100 * 2, i / 100 * 2)).collect();
    let (a, ground) = read("a.svg", &format!("<svg viewBox='0 0 200 200'><rect width='200' height='200' fill='#123456'/><path d='{dots}'/></svg>"), false).expect("a picture");
    assert_eq!((a.points.len(), a.ends.len(), a.size, ground), (16_004, 4001, [200, 200], Some([0x12, 0x34, 0x56, 255])));
    let d = Drawing::art(Box::leak(Box::new(a)), 200, 200);
    let dark = d.px().iter().filter(|p| **p == 0xff00_0000).count();
    assert_eq!(dark, 4000, "each square is one point");
}
