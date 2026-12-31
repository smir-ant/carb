// The browser has a player, and the keys of the keyboard and the locked screen steer it by themselves. What it shows is copied out of it
// through `glass`.
const el = document.createElement("video"), glass = document.createElement("canvas"), g = glass.getContext("2d", {willReadFrequently: true}); el.playsInline = true; el.preload = "auto";
let url, eye = 0, waits = 0;
const is = () => x.play_is(el.error ? 4 : !url ? 0 : el.readyState < 1 ? 1 : el.paused || el.ended ? 3 : 2, el.currentTime * 1000, (isFinite(el.duration) ? el.duration : 0) * 1000), says = () => { is(); news() };
for (const e of ["loadedmetadata", "durationchange", "play", "pause", "ended", "error", "seeked"]) el.addEventListener(e, says);
// one picture, and the next when there is one
const next = () => { if (waits || !eye || !el.videoWidth) return; waits = 1; const go = () => { waits = 0; copy(); next() }; el.requestVideoFrameCallback ? el.requestVideoFrameCallback(go) : requestAnimationFrame(go) };
const copy = () => { const w = el.videoWidth, h = el.videoHeight; if (!eye || !w) return; if (glass.width != w || glass.height != h) { glass.width = w; glass.height = h }
  g.drawImage(el, 0, 0); const at = x.play_room(w * h); if (at) { memory(Uint8ClampedArray, at, w * h * 4).set(g.getImageData(0, 0, w, h).data); x.play_sees(w); news() } };
for (const e of ["loadeddata", "seeked"]) el.addEventListener(e, () => { copy(); next() });
asks.play = ([does, a], file) => {
  if (does == "put") { if (url) URL.revokeObjectURL(url); el.src = url = URL.createObjectURL(new Blob([file])); if (navigator.mediaSession) navigator.mediaSession.metadata = new MediaMetadata({title: a}) }
  else if (does == "go") a == 1 ? el.play().catch(says) : el.pause();
  else if (does == "to") el.currentTime = a / 1000;
  else if (does == "eye") { eye = +a; copy(); next() }
  else is() };
