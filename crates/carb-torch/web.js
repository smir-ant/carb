// A browser has the light only as a part of the camera, and says whether there is one only when it has the camera.
// `turn`: a camera that comes after the person has changed their mind is let go at once.
let lamp, turn = 0; x.torch_is(navigator.mediaDevices && matchMedia("(pointer:coarse)").matches ? 0 : -1);
asks.torch = ([is]) => { const on = +is, mine = ++turn; lamp?.stop(); lamp = null;
  (async () => { if (!on) return;
    const t = (await navigator.mediaDevices.getUserMedia({video: {facingMode: "environment"}})).getVideoTracks()[0]; if (mine != turn) return t.stop(); lamp = t;
    if (!t.getCapabilities().torch) throw 0; await t.applyConstraints({advanced: [{torch: true}]}) })()
  .then(() => on, e => { if (mine == turn) lamp?.stop(); /* another app has the camera: it lets go some day */ return e.name == "NotReadableError" ? 0 : -1 }).then(n => { if (mine == turn) { x.torch_is(n); news() } }) };
