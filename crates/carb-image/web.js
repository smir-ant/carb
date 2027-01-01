// The browser knows the size of a picture only when it has all of it; then it is made as small as it is wanted. One that is
// broken, or too large for the memory, ends in `catch`: there is no picture.
const picture = async (job, file) => {
  const all = await createImageBitmap(file, {imageOrientation: "from-image"}), at = x.image_fit(job, all.width, all.height);
  if (!at) throw 0;
  const [w, h] = memory(Uint32Array, at, 2), c = document.createElement("canvas"), g = c.getContext("2d", {willReadFrequently: true}); c.width = w; c.height = h;
  // where a browser does not know how to make it smaller, the canvas does
  g.imageSmoothingQuality = "high"; g.drawImage(await createImageBitmap(all, {resizeWidth: w, resizeHeight: h, resizeQuality: "high"}), 0, 0, w, h); all.close();
  const px = g.getImageData(0, 0, w, h).data; memory(Uint8ClampedArray, x.image_room(job), px.length).set(px) };
asks.image = ([job], bytes) => { picture(job, new Blob([bytes])).then(() => 1, () => 0).then(ok => { x.image_is(job, ok); news() }) };
