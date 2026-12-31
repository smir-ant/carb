// An element nobody sees picks, a link saves: every browser has both. Whatever hangs over the page and is no file stays out.
const over = (n, how) => { x.files_end(n, how); news() };
const bring = async (n, dropped, all) => { let worst = 0;
  for (const f of all) { let is = 4;
    if (f.size > x.files_most() >>> 0) is = 3; else try { const b = new Uint8Array(await f.arrayBuffer()); load(new TextEncoder().encode(f.name)); x.files_named(); load(b); x.files_came(dropped); is = 2; news() } catch {}
    worst = Math.max(worst, is) }
  over(n, worst) };
let wish; const box = Object.assign(document.createElement("input"), {type: "file", hidden: true, onchange: () => bring(wish, 0, [...box.files]), oncancel: () => over(wish, 0)}); document.body.append(box);
const has = p => { p.preventDefault(); return p.dataTransfer.types.includes("Files") };
addEventListener("dragover", p => { p.dataTransfer.dropEffect = has(p) ? "copy" : "none" });
addEventListener("drop", p => { if (has(p)) { bring(x.files_begin(), 1, [...p.dataTransfer.files]); news() } });
asks.files = ([of, how, words], bytes) => {
  if (how == 2) { saves(words, new Blob([bytes])); over(of, 2) }
  // outside of a tap a browser opens nothing, and says nothing
  else if (navigator.userActivation?.isActive === false) over(of, 4);
  else { wish = of; box.value = ""; box.accept = words; box.multiple = how == 1; box.click() } };
