// A browser asks the person as soon as a page wants a camera. So nobody wants one before the app asks, unless the person has said
// yes on an earlier day.
const md = navigator.mediaDevices, says = n => { x.camera_is(n); news() };
if (!md?.getUserMedia) x.camera_is(4);
else allowed("camera", says);
// what the camera sees runs in `eye`, and every picture is copied out of there through `glass`. `turn`: what was begun before the
// last change comes too late
const eye = document.createElement("video"), glass = document.createElement("canvas"), g = glass.getContext("2d", {willReadFrequently: true}); eye.muted = eye.playsInline = true;
let track, turn = 0, snaps = 0, mirror;
const stop = () => { turn++; track?.stop(); track = eye.srcObject = null; snaps = 0; glass.width = glass.height = 0 };
const copy = left => { const w = eye.videoWidth, h = eye.videoHeight; if (glass.width != w || glass.height != h) { glass.width = w; glass.height = h }
  g.setTransform(left ? -1 : 1, 0, 0, 1, left ? w : 0, 0); g.drawImage(eye, 0, 0); return [w, h] };
const next = (mine, side) => { const go = () => { if (mine != turn) return; next(mine, side); if (!eye.videoWidth) return; if (snaps) { snaps = 0; film() }
    const [w, h] = copy(mirror), at = x.camera_room(w * h); if (!at) return;
    memory(Uint8ClampedArray, at, w * h * 4).set(g.getImageData(0, 0, w, h).data); x.camera_sees(side, w); news() };
  eye.requestVideoFrameCallback ? eye.requestVideoFrameCallback(go) : requestAnimationFrame(go) };
const start = async side => { stop(); const mine = turn;
  try { const all = await md.getUserMedia({video: {facingMode: side == 1 ? "user" : "environment", width: {ideal: 1280}, height: {ideal: 960}}}), t = all.getVideoTracks()[0];
    if (mine != turn) { t.stop(); return }
    // a computer does not say where its camera looks: at the person
    track = t; mirror = t.getSettings().facingMode != "environment"; eye.srcObject = all; x.camera_has(2, !!t.getCapabilities?.().torch);
    // another app has taken it, or it was pulled out
    t.onended = () => { if (mine == turn) { stop(); says(5) } };
    next(mine, side); await eye.play();
    const those = (await md.enumerateDevices()).filter(d => d.kind == "videoinput").map(d => d.getCapabilities?.().facingMode?.[0]);
    x.camera_has(1, those.every(f => !f) ? those.length > 1 && matchMedia("(pointer:coarse)").matches : those.includes("user") && those.includes("environment"));
    says(2) }
  catch (e) { if (mine != turn) return; stop(); says({NotAllowedError: 3, SecurityError: 3, NotFoundError: 4, OverconstrainedError: 4}[e.name] ?? 5) } };
const film = async () => { let b; const mine = turn;
  // the camera itself takes a finer one than it shows; not every browser has it, nor every camera
  try { b = await new ImageCapture(track).takePhoto() } catch {}
  if (mine != turn) return;
  if (b?.type != "image/jpeg") { copy(false); b = await new Promise(f => glass.toBlob(f, "image/jpeg", .92)) }
  const all = new Uint8Array(b ? await b.arrayBuffer() : 0), at = x.camera_film(all.length); if (at) memory(Uint8Array, at, all.length).set(all); x.camera_photo(); news() };
asks.camera = ([does, how]) => { if (does == "on") start(how); else if (does == "off") stop(); else if (does == "snap") snaps = 1; else if (does == "look") setTimeout(x.camera_looked, 20);
  else track?.applyConstraints({advanced: [{torch: how == 1}]}).catch(() => {}) };
