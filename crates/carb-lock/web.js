// A browser knows its owner by a key that the machine makes for this page and gives out for a finger, a face or its code. The
// first time makes the key, and that already takes the owner. A key that says no may be gone: the next time there is a new one in
// its place, and only the owner can make it.
asks.lock = () => { const mine = "{id}.lock", some = n => crypto.getRandomValues(new Uint8Array(n)), old = bag[mine], name = "{label}", keys = navigator.credentials, userVerification = "required";
  (async () => { if (!await globalThis.PublicKeyCredential?.isUserVerifyingPlatformAuthenticatorAvailable()) return 4;
    const publicKey = {challenge: some(32), userVerification};
    delete bag[mine];
    if (old) { await keys.get({publicKey: {...publicKey, allowCredentials: [{type: "public-key", id: Uint8Array.from(atob(old), c => c.charCodeAt(0))}]}}); bag[mine] = old }
    else { const made = await keys.create({publicKey: {...publicKey, rp: {name}, user: {id: new TextEncoder().encode("{id}"), name, displayName: name}, pubKeyCredParams: [-7, -257].map(alg => ({type: "public-key", alg})), authenticatorSelection: {authenticatorAttachment: "platform", userVerification}}});
      bag[mine] = btoa(String.fromCharCode(...new Uint8Array(made.rawId))) }
    return 2 })().catch(() => 3).then(n => { x.lock_said(n); news() }) };
