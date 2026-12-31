// The person may turn away from the sheet: that is no trouble, and all other trouble stands in the console.
const give = what => navigator.share(what).catch(e => { if (e.name != "AbortError") reportError(e) });
const png = new File([], "a.png", {type: "image/png"}), takes = f => !!navigator.canShare?.({files: [f]});
x.share_can(takes(png));
// an address; a file, with its kind; a text
asks.share = ([name, type, is], bytes) => { if (is != null) return give({text: type});
  // a page of another machine opens beside ours and knows nothing of it; a program just opens
  if (type == null) return /^http/.test(name) ? open(name, "_blank", "noopener") : location.href = name;
  const f = new File([bytes], name, {type});
  // a browser shares only kinds it knows: any other it puts where it puts what it brings
  if (takes(f)) give({files: [f]}); else saves(name, f); };
