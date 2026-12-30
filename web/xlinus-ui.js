// Tap zones for the game (src/ui.rs). Browsers open the phone keyboard,
// share a score, write to the clipboard or open a tab only inside a real tap
// or click, so the game says where its zones are and this acts on the tap.
// Load after mq_js_bundle.js and before load("xlinus.wasm").
miniquad_add_plugin({
  name: "xlinus_ui",
  version: 1,
  register_plugin: function (importObject) {
    const inbox = [];
    let zones = [];
    let pending = new Uint8Array(0);
    const canvas = document.getElementById("glcanvas");
    const form = document.getElementById("kbform");
    const input = document.getElementById("kb");
    const touchy = window.matchMedia && window.matchMedia("(pointer: coarse)").matches;
    // A picture of the final screen, ready before the tap: the share menu
    // must open within the tap, with no time to make one then.
    let shot = null;
    const canSharePng = function (file) {
      try { return !!(navigator.canShare && navigator.canShare({ files: [file] })); } catch (e) { return false; }
    };

    const reply = function (text) {
      inbox.push(new TextEncoder().encode(text));
    };
    const pageUrl = function () {
      return location.origin + location.pathname;
    };

    const hit = function (x, y) {
      const r = canvas.getBoundingClientRect();
      const cx = x - r.left, cy = y - r.top;
      return zones.find(function (z) { return cx >= z.x && cx <= z.x + z.w && cy >= z.y && cy <= z.y + z.h; });
    };

    const act = function (z, isTouch) {
      if (z.kind === "kb") {
        // Phones only: a desktop has a keyboard already.
        if (!isTouch) return;
        if (document.activeElement !== input) input.value = z.payload;
        input.focus();
      } else if (z.kind === "share") {
        const text = z.payload;
        if (isTouch && navigator.share) {
          // With a picture, some apps drop a separate url: keep it in the text.
          const data = shot && canSharePng(shot)
            ? { files: [shot], text: text + " " + pageUrl() }
            : { text: text, url: pageUrl() };
          navigator.share(data).then(
            function () { reply("shared\tshared"); },
            function (e) { if (!e || e.name !== "AbortError") reply("shared\tfailed"); }
          );
        } else if (navigator.clipboard && navigator.clipboard.writeText) {
          navigator.clipboard.writeText(text + " " + pageUrl()).then(
            function () { reply("shared\tcopied"); },
            function () { reply("shared\tfailed"); }
          );
        } else {
          reply("shared\tfailed");
        }
      } else if (z.kind === "open") {
        window.open(new URL(z.payload, location.href).href, "_blank", "noopener");
      }
    };

    canvas.addEventListener("mousedown", function (e) {
      const z = hit(e.clientX, e.clientY);
      if (z) act(z, false);
    });
    canvas.addEventListener("touchend", function (e) {
      const t = e.changedTouches && e.changedTouches[0];
      const z = t && hit(t.clientX, t.clientY);
      if (z) act(z, true);
    });

    input.addEventListener("input", function () { reply("typed\t" + input.value); });
    input.addEventListener("focus", function () { reply("focus\t1"); });
    input.addEventListener("blur", function () { reply("focus\t0"); });
    form.addEventListener("submit", function (e) {
      e.preventDefault();
      reply("enter\t" + input.value);
      input.blur();
    });

    importObject.env.xl_ui_zones = function (ptr, len) {
      const text = new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, ptr, len));
      zones = text.split("\n").filter(Boolean).map(function (line) {
        const f = line.split(" ");
        return { x: +f[0], y: +f[1], w: +f[2], h: +f[3], kind: f[4], payload: f.slice(5).join(" ") };
      });
      if (!zones.some(function (z) { return z.kind === "share"; })) shot = null;
      // Typing is over: put the keyboard away.
      if (!zones.some(function (z) { return z.kind === "kb"; }) && document.activeElement === input) input.blur();
    };
    importObject.env.xl_ui_poll_len = function () {
      pending = inbox.shift() || new Uint8Array(0);
      return pending.length;
    };
    importObject.env.xl_ui_poll_get = function (ptr, len) {
      new Uint8Array(wasm_memory.buffer, ptr, len).set(pending.subarray(0, len));
      pending = new Uint8Array(0);
    };
    importObject.env.xl_ui_touch = function () {
      return touchy ? 1 : 0;
    };
    importObject.env.xl_ui_files = function () {
      if (!touchy || typeof File === "undefined") return 0;
      return canSharePng(new File([new Uint8Array(8)], "xlinus.png", { type: "image/png" })) ? 1 : 0;
    };
    importObject.env.xl_ui_picture = function (ptr, len, w, h) {
      if (!w || !h || len !== w * h * 4) return;
      const src = document.createElement("canvas");
      src.width = w;
      src.height = h;
      src.getContext("2d").putImageData(new ImageData(new Uint8ClampedArray(wasm_memory.buffer.slice(ptr, ptr + len)), w, h), 0, 0);
      // At most 1200 pixels wide: plenty for a chat or a post.
      const scale = Math.min(1, 1200 / w);
      const out = document.createElement("canvas");
      out.width = Math.round(w * scale);
      out.height = Math.round(h * scale);
      const g = out.getContext("2d");
      g.imageSmoothingEnabled = scale < 1;
      g.drawImage(src, 0, 0, out.width, out.height);
      out.toBlob(function (blob) {
        if (blob) shot = new File([blob], "xlinus-score.png", { type: "image/png" });
      }, "image/png");
    };
  },
});
