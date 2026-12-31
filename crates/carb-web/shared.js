// What several parts do alike, each in one line: it comes into a page if the script of one of its parts calls it.

// What the person has said to this on an earlier day, now and whenever that changes. `says`: 2 yes, 3 no, 0 not asked yet.
const allowed = (name, says) => navigator.permissions?.query({name}).then(p => { const is = () => says({granted: 2, denied: 3}[p.state] ?? 0); p.onchange = is; if (p.state != "prompt") is() }).catch(() => {});
// Into the folder where a browser puts what it has loaded.
const saves = (name, what) => { const a = document.createElement("a"); a.href = URL.createObjectURL(what); a.download = name; a.click(); setTimeout(() => URL.revokeObjectURL(a.href), 6e4) };
// A script for the thread that a browser has for sound. Edge takes no `blob:` for a page from a disk, and `data:` not every browser has always taken.
const worklet = (c, script) => { const add = from => c.audioWorklet.addModule(from); const own = URL.createObjectURL(new Blob([script], {type: "text/javascript"})); return add(own).finally(() => URL.revokeObjectURL(own)).catch(() => add("data:text/javascript," + encodeURIComponent(script))) };
