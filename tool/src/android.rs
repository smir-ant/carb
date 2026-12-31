//! The APK: Rust library, Java, manifest, resources; the same inputs give the same bytes. No Gradle.
use crate::{App, Error, Part, files, icon, io_at, library, program, pack::{self, Entry, Method}, read, run, signs, text, tools, who, with_suffix, write};
use std::{fs, path::{Path, PathBuf}, process::Command};

#[derive(Clone, Copy)]
pub struct Abi { pub target: &'static str, pub dir: &'static str, pub machine: &'static str, pub short: &'static str, /** its number in the lists of Google */ pub google: u8, /** names of functions stay in, and `simpleperf` may look inside */ pub profile: bool }
pub const ARM64: Abi = Abi { target: "aarch64-linux-android", dir: "arm64-v8a", machine: "aarch64linux", short: "arm64", google: 3, profile: false };
pub const X86: Abi = Abi { target: "x86_64-linux-android", dir: "x86_64", machine: "elf_x86_64", short: "x86", google: 5, profile: false };
const MIN: &str = "30";

struct Kit { /** where they stand: what lies there they are told of from there */ near: PathBuf, build: PathBuf, jdk: PathBuf, android: PathBuf }
impl Kit {
    fn find(near: &Path) -> Result<Kit, Error> { Ok(Kit { near: near.into(), build: tools::installed("build-tools")?, jdk: tools::installed("jdk")?.join("bin"), android: tools::installed("platform")?.join("android.jar") }) }
    fn at(&self, dir: &Path, name: &str) -> Command { let mut c = Command::new(program(dir, name)); c.current_dir(&self.near); c }
    fn bt(&self, name: &str) -> Command { self.at(&self.build, name) }
    /// Without the variables that would change what the pinned Java does.
    fn java(&self, name: &str) -> Command {
        let mut c = self.at(&self.jdk, name);
        for k in ["JAVA_TOOL_OPTIONS", "_JAVA_OPTIONS", "JDK_JAVA_OPTIONS", "CLASSPATH"] { c.env_remove(k); }
        c
    }
    fn jar(&self, jar: &str) -> Command { let mut c = self.java("java"); c.arg("-cp").arg(self.build.join("lib").join(jar)); c }
}
/// The library. `-zdefs`: a name nobody defines stops the link, and that is how a possible panic is found.
pub fn so(app: &App, abi: Abi) -> Result<PathBuf, Error> {
    link(app, abi, true).map_err(|e| who::panics(&app.home, e, || link(app, abi, false)))
}
fn link(app: &App, abi: Abi, closed: bool) -> Result<PathBuf, Error> {
    let stubs = stubs(app, abi)?;
    let mut flags = vec!["-Clinker=rust-lld".into(), "-Clinker-flavor=ld.lld".into(), format!("-Clink-arg=-L{}", stubs.display()), "-Cforce-unwind-tables=no".into(),
        format!("-Clink-arg=-z{}", if closed { "defs" } else { "undefs" }), "-Clink-args=-znow -zrelro --gc-sections --hash-style=gnu -zmax-page-size=16384 --pack-dyn-relocs=android+relr --no-eh-frame-hdr --icf=all --bp-compression-sort=both --build-id=none".into(),
        format!("-Clink-arg=-T{}", app.shells[0].join("discard.ld").display())];
    // a processor that miscounts an address at the end of a page (Cortex-A53, 843419)
    if abi.short == "arm64" { flags.push("-Clink-arg=--fix-cortex-a53-843419".into()); flags.extend(arm(app.fast)) }
    if closed && !abi.profile { flags.push("-Cstrip=symbols".into()) }
    library(app, abi.target, &flags)
}
/// How the commands of an ARM processor are written, besides `SMALL`.
pub fn arm(fast: bool) -> Vec<String> {
    // The compiler would cut out of functions what several of them have in common: that saves 4 % of the code, but packed it
    // is 2 % more, and each cut is a jump.
    // Two words that save more are left out on purpose. `-Ccode-model=tiny` (0.5 %) counts on a library of less than a million
    // bytes: an app with a few pictures in it would not be built. `-homogeneous-prolog-epilog` (1.5 %) turns on a way of
    // writing functions that hardly anybody uses: a mistake in it would be seen by the person on the phone first.
    let mut words = vec!["-Cllvm-args=-enable-machine-outliner=never".into()];
    // It would also put commands in the order in which the processor waits least for them. Left as they are written they are more
    // like each other, and packed 2.4 % less; a frame then takes 4 % longer on the realme, 1 % on the Samsung (2026-12-27)
    if !fast { words.extend(["-Cllvm-args=-enable-misched=false", "-Cllvm-args=-enable-post-misched=false"].map(Into::into)) }
    words
}
/// Empty libraries with the names of `system.txt`: what the linker has to know of Android, without its 700 MB kit.
fn stubs(app: &App, abi: Abi) -> Result<PathBuf, Error> {
    let dir = app.home.join("target/carb/system").join(abi.short);
    for l in text(&app.shells[0].join("system.txt"))?.lines().filter(|l| l.starts_with("lib")) {
        let mut words = l.split_whitespace();
        let Some(lib) = words.next() else { continue };
        let names = dir.join(format!("{lib}.names"));
        write(&names, words.map(|w| format!("{w} = 0;\n")).collect::<String>())?;
        // Android gives each name in one version only, so the library does not ask for one
        run(Command::new(tools::llvm_tool(&app.home, "rust-lld")?).args(["-flavor", "gnu", "-shared", "-m", abi.machine]).arg(format!("-soname={lib}")).arg(&names).arg("-o").arg(dir.join(lib)))?;
    }
    Ok(dir)
}
/// The Java, the resources and the words for R8 of the shell and of the parts, under the project itself: the tools of Android are told
/// of a file from where they stand, and need not know the letters of a folder above it.
fn near(app: &App, work: &Path) -> Result<(PathBuf, Vec<Part>), Error> {
    let all = work.join("from");
    let copy = |from: &Path, what: &str, to: &Path| { for f in files(&from.join(what))? { write(&to.join(f.strip_prefix(from).unwrap_or(&f)), read(&f)?)? } Ok::<_, Error>(()) };
    let shell = all.join("carb-android");
    for d in ["java", "res"] { copy(&app.shells[0], d, &shell)? }
    for f in ["AndroidManifest.xml", "keep.txt"] { write(&shell.join(f), read(&app.shells[0].join(f))?)? }
    let parts = app.android.iter().map(|p| { let dir = all.join(&p.is); if p.dir.join("android").is_dir() { copy(&p.dir, "android", &dir)? } Ok(Part { is: p.is.clone(), dir }) }).collect::<Result<_, Error>>()?;
    Ok((shell, parts))
}
fn dex(app: &App, (shell, parts): (&Path, &[Part]), kit: &Kit, work: &Path) -> Result<Vec<u8>, Error> {
    let mut java = files(&shell.join("java"))?;
    for p in parts { java.extend(p.java()?) }
    java.extend(files(&work.join("named"))?);
    let (classes, out) = (work.join("classes"), work.join("dex"));
    for d in [&classes, &out] { fs::create_dir_all(d).map_err(io_at(d))? }
    run(kit.java("javac").args(["-source", "11", "-target", "11", "-encoding", "UTF-8", "-Xlint:all,-options,-deprecation", "-Werror", "-implicit:none", "-cp"]).arg(&kit.android).arg("-d").arg(&classes).args(java))?;
    // what is only for writing, for keeping something or for parts, R8 leaves out where there is nothing of the kind
    let [(_, writes), (_, keeps), _] = app.does;
    let small = !worded(parts)?.is_empty();
    let all = [("writes", writes, "Rust { native java.lang.String says(int); }"), ("keeps", keeps, "Rust { native int save(); }"), ("joined", !parts.is_empty(), "Away { static int news(); }"), ("small", small, "")];
    let does: String = all.iter().map(|(word, is, named)| {
        format!("-assumevalues class carb.rt.Main {{ static boolean {word} return {is}; }}\n{}", if *is && !named.is_empty() { format!("-keep class carb.rt.{named}\n") } else { String::new() })
    }).collect();
    write(&work.join("does.txt"), does)?;
    // R8 is D8 that also drops and shortens; the names it gave are in `names.txt`, for a trace from a phone
    run(kit.jar("d8.jar").args(["com.android.tools.r8.R8", "--release", "--min-api", MIN, "--lib"]).arg(&kit.android).arg("--pg-conf").arg(shell.join("keep.txt")).arg("--pg-conf").arg(work.join("named.txt")).arg("--pg-conf").arg(work.join("does.txt"))
        .arg("--pg-map-output").arg(work.join("names.txt")).arg("--output").arg(&out).args(files(&classes)?))?;
    crate::dex::unsigned(read(&out.join("classes.dex"))?).ok_or_else(|| Error::Failed("R8 signs its work in another way now: `tool/src/dex.rs`".into()))
}
/// What the parts say of the window itself, in `android/window.txt`: that it may be in the corner of the screen.
fn worded(parts: &[Part]) -> Result<String, Error> { parts.iter().map(|p| p.text("android/window.txt")).collect() }
/// How a window of an app hears of what changes: by itself, and is not made anew for that.
const WINDOW: &str = "android:windowSoftInputMode=\"adjustResize\" android:configChanges=\"mcc|mnc|locale|touchscreen|keyboard|keyboardHidden|navigation|orientation|screenLayout|uiMode|screenSize|smallestScreenSize|density|layoutDirection|colorMode|grammaticalGender|fontScale|fontWeightAdjustment|assetsPaths\"";
/// The window that `Over.java` is: what comes in it comes and goes by itself.
const OVER: &str = "<activity android:name=\"carb.rt.Over\" android:exported=\"false\" android:theme=\"@style/Over\" android:launchMode=\"singleTask\" android:taskAffinity=\"\" android:excludeFromRecents=\"true\" {window} />\n";
const LOOK_OVER: &str = "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><style name=\"Over\" parent=\"Carb\"><item name=\"android:windowIsTranslucent\">true</item><item name=\"android:windowBackground\">@android:color/transparent</item>\
<item name=\"android:windowAnimationStyle\">@null</item></style></resources>\n";
/// The manifest and the resources of the shell, of the app (`apps/<app>/android/res`) and the colour of the page.
fn resources(app: &App, (shell, from): (&Path, &[Part]), kit: &Kit, work: &Path, profile: bool) -> Result<Vec<Entry>, Error> {
    let manifest = work.join("AndroidManifest.xml");
    // what a part needs goes before the application, what it has goes into it
    let (mut needs, mut parts) = (String::new(), String::new());
    for p in from {
        let s = p.text("android/manifest.xml")?;
        let (before, inside) = s.split_once("<application>").and_then(|(b, i)| Some((b, i.split_once("</application>")?.0))).unwrap_or((s.trim_end().trim_end_matches("</manifest>"), ""));
        needs += before.split_once('>').map_or("", |b| b.1);
        parts += inside;
    }
    // `files = { sent = ["image/*", "text/plain"] }`: a word of a part with a piece of the manifest of its own, `android/sent.xml`,
    // and its line with `{sent}` once for each. An app that does not say the word has nothing of the piece
    for p in from { for (word, all) in app.said.get(p.name()).and_then(toml::Value::as_table).into_iter().flatten() {
        let Some(all) = all.as_array().and_then(|a| a.iter().map(toml::Value::as_str).collect::<Option<Vec<_>>>()) else { continue };
        let (piece, key) = (p.text(&format!("android/{word}.xml"))?, format!("{{{word}}}"));
        if piece.is_empty() || all.is_empty() || all.iter().any(|s| s.contains(['"', '<', '&', '{'])) { return Err(Error::Failed(format!("{}: [package.metadata.carb] {} hears no `{word} = {all:?}`", app.name, p.name()))) }
        for l in piece.lines() { if l.contains(&key) { for v in &all { parts += &l.replace(&key, v); parts += "\n" } } else { parts += l; parts += "\n" } }
    } }
    // a person is asked for neither: the system gives them with the app, before Android 13 the first, since then the second
    if needs.contains("{exact}") {
        needs = needs.replace("{exact}", "");
        if app.said.get("exact").and_then(toml::Value::as_bool) == Some(true) { needs += "<uses-permission android:name=\"android.permission.SCHEDULE_EXACT_ALARM\" android:maxSdkVersion=\"32\" /><uses-permission android:name=\"android.permission.USE_EXACT_ALARM\" />\n" }
    }
    let own = text(&shell.join("AndroidManifest.xml"))?;
    // there `\\` begins a sign, and `@` or `?` at the beginning another place where the text is
    let label = app.label.replace('\\', "\\\\");
    let label = signs(&if label.starts_with(['@', '?']) { format!("\\{label}") } else { label });
    // a window without a page, once, however many parts open one
    if parts.contains("{over}") { parts = parts.replace("{over}", "") + OVER }
    if own.contains("<uses-permission") { return Err(Error::Failed("the shell asks for a right of the person, and with it every app: that is for a part".into())) }
    write(&manifest, own.replace("{needs}", &needs).replace("{parts}", &parts).replace("{window}", &format!("{WINDOW} {}", worded(from)?.trim_end())).replace("{id}", &app.id).replace("{code}", &app.code.to_string()).replace("{version}", &app.version).replace("{label}", &label)
        .replace("{profile}", if profile { "<profileable android:shell=\"true\" />" } else { "" }))?;
    let made = work.join("res");
    for (dir, c) in ["values", "values-night"].iter().zip(&app.page) {
        write(&made.join(dir).join("page.xml"), format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><style name=\"Page\" parent=\"Carb\"><item name=\"android:windowBackground\">{c}</item></style></resources>\n"))?;
    }
    write(&made.join("drawable/icon.xml"), icon::android(app)?)?;
    if parts.contains(OVER) { write(&made.join("values/over.xml"), LOOK_OVER)? }
    let mut java = String::new();
    for p in from { for f in p.java()? { java += &text(&f)? } }
    if java.contains("R.drawable.sign") {
        let (sign, colour) = icon::sign(app)?;
        write(&made.join("drawable-xxxhdpi/sign.png"), sign)?;
        write(&made.join("values/sign.xml"), format!("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources><color name=\"sign\">{colour}</color></resources>\n"))?;
    }
    let mut link = kit.bt("aapt2");
    // which kit it was made with is nobody's business; Java knows a resource by the number that `R` has for it
    link.args(["link", "--no-compile-sdk-metadata", "--custom-package", "carb.rt", "--java"]).arg(work.join("named")).arg("-I").arg(&kit.android).arg("--manifest").arg(&manifest).arg("--proguard").arg(work.join("named.txt")).arg("--output-text-symbols").arg(work.join("ids.txt"));
    let mut all = vec![shell.join("res"), made];
    let own = app.dir.join("android/res");
    if own.is_dir() { all.push(own) }
    for p in from {
        let (res, to) = (p.dir.join("android/res"), work.join("parts").join(p.name()));
        if !res.is_dir() { continue }
        // only a text has words of the app in it
        for f in files(&res)? { let is = if f.extension().is_some_and(|e| e == "xml") { app.say(p, &text(&f)?)?.into() } else { read(&f)? }; write(&to.join(f.strip_prefix(&res).unwrap_or(&f)), is)? }
        all.push(to);
    }
    for (i, res) in all.into_iter().enumerate() {
        // file by file: told of a folder that is called in letters from beyond the language of the system, it finds nothing in it
        // and says nothing
        let flat = work.join(format!("res{i}"));
        fs::create_dir_all(&flat).map_err(io_at(&flat))?;
        run(kit.bt("aapt2").arg("compile").args(files(&res)?).arg("-o").arg(&flat))?;
        link.args(files(&flat)?);
    }
    let (long, short, keep) = (work.join("long.zip"), work.join("short.zip"), work.join("keep.cfg"));
    run(link.arg("-o").arg(&long))?;
    // Nobody on a phone reads what a resource is called, and every file of them has its name there three times. Only a sound is
    // called by its name, for the system keeps that from one version of the app to the next. And of an `id` there is nothing but
    // its name: its number stands wherever it is used
    let ids: String = text(&work.join("ids.txt"))?.lines().filter_map(|l| Some(format!("id/{}#remove\n", l.strip_prefix("int id ")?.split(' ').next()?))).collect();
    write(&keep, ids + &from.iter().map(|p| files(&p.dir.join("android/res/raw")).unwrap_or_default()).chain([files(&app.dir.join("android/res/raw")).unwrap_or_default()]).flatten()
        .filter_map(|f| Some(format!("raw/{}#no_collapse\n", f.file_stem()?.to_str()?))).collect::<String>())?;
    run(kit.bt("aapt2").args(["optimize", "--collapse-resource-names", "--shorten-resource-paths", "--deduplicate-entry-values", "--resources-config-path"]).arg(&keep).arg("-o").arg(&short).arg(&long))?;
    // what must lie there as it is, aapt2 has not packed: Android refuses a package whose table of resources is, and its players
    // open a sound right where it lies
    pack::open(&read(&short)?).ok_or_else(|| Error::Failed(format!("{}: not what aapt2 writes", short.display())))
}
fn work(app: &App, abi: Abi) -> PathBuf { app.home.join("target/carb").join(format!("{}-{}", app.name, abi.short)) }
/// The package before it is signed: each signature is another one, the rest is the same for the same sources.
pub fn unsigned(app: &App, abi: Abi) -> PathBuf { work(app, abi).join("unsigned.apk") }
pub fn apk(app: &App, abi: Abi) -> Result<PathBuf, Error> {
    let at = tools::home()?;
    package(app, abi).map_err(|e| if at.to_string_lossy().is_ascii() { e } else { Error::Failed(format!("{e}\n(the tools of Android lie in {}, and may not know such letters: a folder of carb with a plain name would do)", at.display())) })
}
fn package(app: &App, abi: Abi) -> Result<PathBuf, Error> {
    let kit = Kit::find(&app.home)?;
    let work = work(app, abi);
    if work.exists() { fs::remove_dir_all(&work).map_err(io_at(&work))? }
    let (shell, parts) = near(app, &work)?;
    let from = (shell.as_path(), parts.as_slice());
    let mut all = resources(app, from, &kit, &work, abi.profile)?;
    all.push(Entry { name: "classes.dex".into(), data: dex(app, from, &kit, &work)?, method: Method::Deflate });
    let lib = read(&so(app, abi)?)?;
    let lib = if abi.profile { lib } else { crate::elf::short(&lib).ok_or_else(|| Error::Failed("the linker writes a library in another way now: `tool/src/elf.rs`".into()))? };
    all.push(Entry { name: format!("lib/{}/libapp.so", abi.dir), data: lib, method: Method::Deflate });
    let (plain, apk) = (unsigned(app, abi), app.out.join(format!("{}-{}{}.apk", app.name, abi.short, if abi.profile { "-profile" } else { "" })));
    write(&plain, pack::write(all).map_err(|why| Error::Failed(format!("{}: {why}", plain.display())))?)?;
    let (block, sign) = (work.join("block"), work.join("Sign.java"));
    write(&sign, include_str!("../Sign.java"))?;
    run(kit.jar("apksigner.jar").arg(&sign).arg(key(&kit)?).arg(MIN).arg(&plain).arg(&block))?;
    let (made, all) = (work.join("signed.apk"), pack::signed(&read(&plain)?, &read(&block)?).ok_or_else(|| Error::Failed(format!("{}: no block of signatures", block.display())))?);
    write(&made, &all)?;
    run(kit.jar("apksigner.jar").args(["com.android.apksigner.ApkSignerTool", "verify", "-Werr", "--min-sdk-version", MIN]).arg(&made))?;
    run(kit.bt("zipalign").args(["-c", "-P", "16", "4"]).arg(&made))?;
    write(&apk, all)?;
    Ok(apk)
}
/// The same app as Google Play takes it, a bundle (AAB): beside the package, whenever there is a key to give it out with; none, if
/// Google would not take that key or would change the name: its tool takes a `\` out of it. It puts together the packages that people get, so here it is told to make one of all there is.
pub fn bundle(app: &App, abi: Abi) -> Result<Option<PathBuf>, Error> {
    if abi.profile || std::env::var_os(KEY).is_none() || app.label.contains('\\') { return Ok(None) }
    let (kit, work) = (Kit::find(&app.home)?, work(app, abi));
    let (proto, plain, made) = (work.join("proto.zip"), work.join("bundle.zip"), work.join("bundle.aab"));
    run(kit.bt("aapt2").args(["convert", "--output-format", "proto", "-o"]).arg(&proto).arg(work.join("short.zip")))?;
    let open = |p: &Path| pack::open(&read(p)?).ok_or_else(|| Error::Failed(format!("{}: not a zip of ours", p.display())));
    // Google packs it anew, so here nobody waits for that
    let mut all: Vec<Entry> = open(&proto)?.into_iter().map(|e| Entry { name: format!("base/{}{}", if e.name == "AndroidManifest.xml" { "manifest/" } else { "" }, e.name), data: e.data, method: Method::Store }).collect();
    for e in open(&unsigned(app, abi))? {
        let to = if e.name.ends_with(".dex") { "base/dex/" } else if e.name.starts_with("lib/") { "base/" } else { continue };
        all.push(Entry { name: format!("{to}{}", e.name), data: e.data, method: Method::Store })
    }
    all.push(Entry { name: "base/native.pb".into(), data: field(1, &[field(1, format!("lib/{}", abi.dir).as_bytes()), field(2, &field(1, &[8, abi.google]))].concat()), method: Method::Store });
    all.push(Entry { name: "BundleConfig.pb".into(), data: config(), method: Method::Store });
    write(&plain, pack::write(all).map_err(|why| Error::Failed(format!("{}: {why}", plain.display())))?)?;
    run(kit.jar("apksigner.jar").arg(work.join("Sign.java")).arg(key(&kit)?).arg(&plain).arg(&made))?;
    if !made.is_file() { return Ok(None) }
    let to = app.out.join(format!("{}-{}.aab", app.name, abi.short));
    write(&to, read(&made)?)?;
    Ok(Some(to))
}
/// A piece of what Google writes its lists in (protobuf): its number, how long it is, and what is in it.
fn field(n: u8, b: &[u8]) -> Vec<u8> { [&[n << 3 | 2, b.len() as u8][..], b].concat() }
/// `BundleConfig` of Google's `bundletool`, by whose rules a bundle is read: this version of them.
fn config() -> Vec<u8> {
    // Of an app like ours a package for each screen and language weighs more than it leaves out. The library has one of its own, a KB more:
    // only by that Google knows on which processors the app runs at all, and does not give it to a phone that could not open it
    let whole = [field(1, &[8, 1]), field(1, &[8, 2, 16, 1]), field(1, &[8, 3, 16, 1])].concat();
    // the library lies in it as it is, at a border of 16 KB: a phone runs it where it lies
    let library = [8, 1, 16, 2];
    [field(1, &field(2, b"1.18.3")), field(2, &[field(1, &whole), field(2, &library)].concat())].concat()
}
/// Where the key of a person lies. Its password has a place of its own, `CARB_KEY_PASSWORD`, and only `Sign.java` reads it: it is in no file, in no
/// command that others on this machine could see, and in no message.
pub const KEY: &str = "CARB_KEY";
/// The key of whoever sends the app out; or the one of this machine, for trying out only, whose password is no secret.
fn key(kit: &Kit) -> Result<PathBuf, Error> {
    if let Some(own) = std::env::var_os(KEY) {
        // the tools stand somewhere else
        let own = std::path::absolute(own).map_err(io_at(&kit.near))?;
        if !own.is_file() { return Err(Error::Failed(format!("{KEY} says {}, and there is no such file", own.display()))) }
        if std::env::var_os("CARB_KEY_PASSWORD").is_none() { return Err(Error::Failed(format!("{KEY} names a key, and CARB_KEY_PASSWORD does not say its password"))) }
        return Ok(own)
    }
    let key = tools::home()?.join(".tools/carb-debug.p12");
    if !key.is_file() {
        let half = with_suffix(&key, ".partial");
        run(kit.java("keytool").args(["-genkeypair", "-storetype", "PKCS12", "-storepass", "android", "-alias", "carb-debug", "-keyalg", "EC", "-groupname", "secp256r1", "-sigalg", "SHA256withECDSA", "-validity", "10950", "-dname", "CN=carb debug", "-keystore"]).arg(&half))?;
        fs::rename(&half, &key).map_err(io_at(&key))?;
    }
    Ok(key)
}
