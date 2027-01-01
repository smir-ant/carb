// What a part asks of its script, `asks.buzz = (words, bytes) => …`: the bytes are there until the program is called again. What
// fails in there stays there, and the page goes on without it.
const asks = {}, room = part => { try { part() } catch (e) { reportError(e) } };
const hear = () => { for (let at; at = x.asks();) { const [words, n, bytes, m] = memory(Uint32Array, at, 4), [part, ...all] = new TextDecoder().decode(memory(Uint8Array, words, n)).split("\0"); room(() => asks[part](all, memory(Uint8Array, bytes, m))) } };
// What a part keeps in the browser. Where nothing may be kept, it is kept as long as the page is open.
let bag = {}; try { bag = localStorage } catch {}
