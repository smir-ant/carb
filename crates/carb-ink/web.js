// Before the page has them; a pen that is turned round presses the sixth button.
for (const e of ["down", "move", "up"]) addEventListener("pointer" + e, p => { for (const q of [...p.getCoalescedEvents?.() ?? [], p]) x.ink_is(q.timeStamp, q.pointerType == "pen" && (q.pressure * 255 || 1), q.buttons & 32) }, true);
