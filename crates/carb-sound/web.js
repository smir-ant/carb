// A second copy of the program makes the sound, on the thread a browser has for that (it needs a page that came by https or
// from a disk). What goes over to it are words: the address of a wave, or 0, stop. It says after how many words it fell
// silent, and if there was none since, the device is let go.
const there = `registerProcessor("carb", class extends AudioWorkletProcessor {
  constructor({processorOptions: module}) { super(); const x = this.x = new WebAssembly.Instance(module, {}).exports; this.words = this.said = 0; this.port.onmessage = ({data}) => { this.words++; data ? x.sound_play(data) : x.sound_stop() } }
  process(_, [[left, right]]) { const at = this.x.sound_frames(sampleRate);
    if (at) { const v = new Int16Array(this.x.memory.buffer, at, 256); for (let i = 0; i < 128; i++) { left[i] = v[2 * i] / 32768; right[i] = v[2 * i + 1] / 32768 } }
    else if (this.said != this.words) this.port.postMessage(this.said = this.words);
    return true } })`;
let a, copy, words = 0, still = 0;
const begin = () => copy ??= (async () => { a = new AudioContext; a.suspend();
  await worklet(a, there);
  const n = new AudioWorkletNode(a, "carb", {numberOfInputs: 0, outputChannelCount: [2], processorOptions: (await program).module});
  n.port.onmessage = ({data}) => { if (data == words) { a.suspend(); still = data } }; n.connect(a.destination); return n.port })().catch(() => { a?.close(); a = null });
// the first of it can hold a page up for half a second: better after the first picture than under a finger
if (globalThis.AudioWorkletNode) requestAnimationFrame(() => setTimeout(begin));
asks.sound = ([at]) => { if (at == 0 && words == still) return;
  // before the person has touched the page it may not sound, and then it is too late
  if (!globalThis.AudioWorkletNode || navigator.userActivation?.hasBeenActive === false) return;
  words++; begin(); a?.resume(); copy.then(port => port?.postMessage(+at)) };
