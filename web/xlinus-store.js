// Keeps the xLinus top ten in the browser's localStorage.
// Load after mq_js_bundle.js and before load("xlinus.wasm").
miniquad_add_plugin({
  name: "xlinus_store",
  version: 1,
  register_plugin: function (importObject) {
    const KEY = "xlinus-scores";
    const get = function () {
      try { return localStorage.getItem(KEY) || ""; } catch (e) { return ""; }
    };
    // Read once in xl_store_len and hand the same bytes to xl_store_get, so
    // another tab saving in between cannot change the length.
    let pending = new Uint8Array(0);
    importObject.env.xl_store_len = function () {
      pending = new TextEncoder().encode(get());
      return pending.length;
    };
    importObject.env.xl_store_get = function (ptr, len) {
      new Uint8Array(wasm_memory.buffer, ptr, len).set(pending.subarray(0, len));
      pending = new Uint8Array(0);
    };
    importObject.env.xl_store_set = function (ptr, len) {
      const text = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
      try { localStorage.setItem(KEY, text); } catch (e) { /* private mode: no saving */ }
    };
  },
});
