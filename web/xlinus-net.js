// The world top ten: fetches for the game (src/net.rs) from the score server
// behind the same site at api/. Where there is none (a copy hosted elsewhere,
// a local file), "top" gets no answer and the game keeps its local board.
// Load after mq_js_bundle.js and before load("xlinus.wasm").
miniquad_add_plugin({
  name: "xlinus_net",
  version: 1,
  register_plugin: function (importObject) {
    const inbox = [];
    let token = null;
    let pending = new Uint8Array(0);
    const online = location.protocol === "https:" || location.protocol === "http:";

    const reply = function (text) {
      inbox.push(new TextEncoder().encode(text));
    };
    const call = async function (method, path, body) {
      const ctl = new AbortController();
      const timer = setTimeout(function () { ctl.abort(); }, 8000);
      try {
        const r = await fetch(path, {
          method: method,
          body: body,
          headers: body ? { "Content-Type": "text/plain;charset=utf-8" } : undefined,
          cache: "no-store",
          credentials: "omit",
          signal: ctl.signal,
        });
        return { ok: r.ok, text: await r.text() };
      } finally {
        clearTimeout(timer);
      }
    };

    const handle = async function (cmd) {
      const f = cmd.split("\t");
      try {
        if (f[0] === "top") {
          const r = await call("GET", "api/top");
          if (r.ok && r.text.startsWith("xlinus-scores 1\n")) reply("top\n" + r.text);
        } else if (f[0] === "run") {
          const r = await call("POST", "api/run", "");
          token = r.ok && /^[0-9a-f]+\.[0-9a-f]{16}\.[0-9a-f]{32}$/.test(r.text.trim()) ? r.text.trim() : null;
        } else if (f[0] === "score" && f.length === 4) {
          if (!token) { reply("refused\ttoken"); return; }
          const t = token;
          token = null; // one score per game
          const r = await call("POST", "api/score", [t, f[1], f[2], f[3]].join("\t"));
          reply(/^(placed|refused)\t/.test(r.text) ? r.text : "refused\tserver");
        }
      } catch (e) {
        if (f[0] === "score") reply("refused\tnetwork");
      }
    };

    importObject.env.xl_net_send = function (ptr, len) {
      const cmd = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
      if (online) handle(cmd);
    };
    // Length first, then the bytes, as in xlinus-store.js.
    importObject.env.xl_net_poll_len = function () {
      pending = inbox.shift() || new Uint8Array(0);
      return pending.length;
    };
    importObject.env.xl_net_poll_get = function (ptr, len) {
      new Uint8Array(wasm_memory.buffer, ptr, len).set(pending.subarray(0, len));
      pending = new Uint8Array(0);
    };
  },
});
