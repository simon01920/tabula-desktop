// Commands go to Rust as requests to this address, which WebView2 keeps for Tauri. For a few milliseconds it does not: while it tells Rust
// that a website in a note wants a window. The request then goes to the network, where the name leads nowhere (`BROWSER` in lib.rs), so Rust
// has not seen it. Tauri would from then on send every command as a message, until the page is loaded again.
const RUST = "http://ipc.localhost/";
const PAUSES = [20, 60, 200, 500, 1_000, 2_000];

/** `fetch`, which asks Rust again when a command did not get there. */
export const steady = (send: typeof fetch): typeof fetch => async (input, init) => {
  for (const pause of String(input).startsWith(RUST) ? PAUSES : []) {
    try {
      return await send(input, init);
    } catch {
      await new Promise((done) => setTimeout(done, pause));
    }
  }
  return send(input, init);
};
