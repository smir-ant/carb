// A browser asks the person as soon as a page wants a microphone. So nobody wants one before the app asks, unless the person has said
// yes on an earlier day.
const md = navigator.mediaDevices, says = n => { x.mic_is(n); news() };
if (!md?.getUserMedia || !globalThis.AudioWorkletNode) x.mic_is(4);
else allowed("microphone", says);
// on the thread that a browser has for sound: 1024 frames at once, for a page is not to be woken by every 128
const there = `registerProcessor("mic", class extends AudioWorkletProcessor { constructor() { super(); this.n = 0; this.v = new Int16Array(1024) }
  process([[v]]) { if (v) for (const f of v) { this.v[this.n++] = Math.max(-1, Math.min(1, f)) * 32767; if (this.n == 1024) { this.port.postMessage(this.v); this.n = 0 } } return true } })`;
// `turn`: what was begun before the last change comes too late
let track, a, turn = 0;
const stop = () => { turn++; track?.stop(); a?.close(); track = a = null };
const start = async () => { stop(); const mine = turn;
  try { const all = await md.getUserMedia({audio: true}), t = all.getAudioTracks()[0];
    if (mine != turn) { t.stop(); return }
    // another app has taken it, or it was pulled out
    track = t; t.onended = () => { if (mine == turn) { stop(); says(5) } };
    // not every browser brings a microphone to another pace than its own
    let from; for (const how of [{sampleRate: 16000}, {}]) try { a?.close(); a = new AudioContext(how); from = a.createMediaStreamSource(all); break } catch {}
    const c = a; await worklet(c, there);
    if (mine != turn) return;
    const n = new AudioWorkletNode(c, "mic"); n.port.onmessage = ({data}) => { if (mine != turn) return; memory(Uint8Array, x.mic_room(2048), 2048).set(new Uint8Array(data.buffer)); x.mic_heard(c.sampleRate) };
    // it says nothing itself; but what leads nowhere, a browser does not run
    from.connect(n).connect(c.destination); c.resume(); says(2) }
  catch (e) { if (mine != turn) return; stop(); says({NotAllowedError: 3, SecurityError: 3, NotFoundError: 4}[e.name] ?? 5) } };
asks.mic = ([on]) => on == 1 ? start() : stop();
