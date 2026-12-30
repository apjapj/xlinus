// xLinus avatars: the page. All drawing decisions (parts, colours, frames,
// layout, GIF) are made by the game's Rust code in the WebAssembly module;
// this file builds the controls and puts pixels on screen.
// Copyright (C) 2026 Piotr Adamiak. GPL-2.0-or-later.
"use strict";

(async () => {
  const bytes = Uint8Array.from(atob(AVATARS_WASM), (c) => c.charCodeAt(0));
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const w = instance.exports;

  const seed = new Uint32Array(2);
  crypto.getRandomValues(seed);
  w.seed(seed[0], seed[1]);

  // Feature numbers, as in avatars/src/lib.rs.
  const F = { hairStyle: 0, hair: 1, skin: 2, glasses: 3, beard: 4, top: 5, shirt: 6, print: 7, ink: 8, legs: 9, trousers: 10 };
  const FEATURES = [
    { id: F.hairStyle, label: "Hair style", names: ["Messy", "Short", "Long", "Curly", "Bald, tufts", "Top-knot", "Bald, shiny"] },
    { id: F.hair, label: "Hair colour", colour: true },
    { id: F.skin, label: "Skin", colour: true },
    { id: F.glasses, label: "Glasses", names: ["No", "Yes"] },
    { id: F.beard, label: "Beard", names: ["No", "Yes"] },
    { id: F.top, label: "Top", names: ["T-shirt", "Hoodie", "Flannel"] },
    { id: F.shirt, label: "Top colour", colour: true },
    { id: F.print, label: "Print", names: ["None", "Penguin", "Stripe", "Block"] },
    { id: F.ink, label: "Print colour", colour: true },
    { id: F.legs, label: "Legs", names: ["Jeans", "Shorts"] },
    { id: F.trousers, label: "Trousers", colour: true },
  ];
  const OUTPUT = {
    crop: { label: "Framing", names: ["Full body", "Head and shoulders"], value: 0 },
    anim: { label: "GIF moves", names: ["Blink", "Wink", "Walk", "Dance", "Rage"], value: 1 },
    size: { label: "Size", names: ["400", "800", "1080"], value: 1 },
    bg: { label: "Background", names: ["Transparent", "Lab floor", "Colour"], value: 1 },
  };
  const BUST = 1;
  const FLOOR = 0x1a1c24;
  let bgColour = 0x2b5fa8;
  const TRANSPARENT = 0xff000000;

  const hex = (n) => "#" + n.toString(16).padStart(6, "0");
  const unhex = (s) => parseInt(s.slice(1), 16);
  const $ = (id) => document.getElementById(id);
  const status = (msg) => { $("status").textContent = msg || " "; };

  // ---------------------------------------------------------- controls

  function choiceRow(parent, label) {
    const row = document.createElement("div");
    row.className = "feature";
    const name = document.createElement("span");
    name.textContent = label;
    const choices = document.createElement("div");
    choices.className = "choices";
    choices.setAttribute("role", "group");
    choices.setAttribute("aria-label", label);
    row.append(name, choices);
    parent.append(row);
    return choices;
  }

  function button(text, onClick) {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = text;
    b.addEventListener("click", onClick);
    return b;
  }

  const refreshers = [];

  for (const f of FEATURES) {
    const box = choiceRow($("look"), f.label);
    const n = w.option_count(f.id);
    const buttons = [];
    for (let i = 0; i < n; i++) {
      let b;
      if (f.colour) {
        const rgb = w.option_rgb(f.id, i);
        b = button("", () => { w.set_feature(f.id, i); changed(); });
        b.className = "swatch";
        b.style.background = hex(rgb);
        b.setAttribute("aria-label", `${f.label} ${hex(rgb)}`);
      } else {
        b = button((f.names && f.names[i]) || `Style ${i + 1}`, () => { w.set_feature(f.id, i); changed(); });
      }
      buttons.push(b);
      box.append(b);
    }
    let picker = null;
    if (f.colour) {
      picker = document.createElement("input");
      picker.type = "color";
      picker.title = "Any colour";
      picker.setAttribute("aria-label", `${f.label}: any colour`);
      picker.addEventListener("input", () => { w.set_rgb(f.id, unhex(picker.value)); changed(); });
      box.append(picker);
    }
    refreshers.push(() => {
      const v = w.get_feature(f.id);
      buttons.forEach((b, i) => b.setAttribute("aria-pressed", String(i === v)));
      if (picker) picker.value = hex(w.get_rgb(f.id));
    });
  }

  for (const [key, o] of Object.entries(OUTPUT)) {
    const box = choiceRow($("output"), o.label);
    const buttons = o.names.map((name, i) => {
      const b = button(name, () => { o.value = i; fitMoves(); changed(); });
      box.append(b);
      return b;
    });
    let picker = null;
    if (key === "bg") {
      picker = document.createElement("input");
      picker.type = "color";
      picker.setAttribute("aria-label", "Background colour");
      picker.value = hex(bgColour);
      picker.addEventListener("input", () => { bgColour = unhex(picker.value); o.value = 2; changed(); });
      box.append(picker);
    }
    refreshers.push(() => {
      buttons.forEach((b, i) => b.setAttribute("aria-pressed", String(i === o.value)));
      if (picker) picker.value = hex(bgColour);
      if (key === "anim") {
        // Walking and dancing happen below the frame in head and shoulders.
        buttons.forEach((b, i) => {
          b.disabled = OUTPUT.crop.value === BUST && w.anim_needs_legs(i) === 1;
          b.title = b.disabled ? "Needs the full body" : "";
        });
      }
    });
  }

  function fitMoves() {
    if (OUTPUT.crop.value === BUST && w.anim_needs_legs(OUTPUT.anim.value) === 1) OUTPUT.anim.value = 1;
  }

  // ---------------------------------------------------------- the speech bubble

  const bubbleBox = choiceRow($("say"), "Bubble");
  const bubbleButtons = ["Off", "On"].map((name, i) => {
    const b = button(name, () => { w.set_bubble(i); changed(); });
    bubbleBox.append(b);
    return b;
  });
  const lineBox = choiceRow($("say"), "Words");
  const textInput = document.createElement("input");
  textInput.type = "text";
  textInput.maxLength = 45;
  textInput.id = "words";
  textInput.setAttribute("aria-label", "Words in the bubble");
  textInput.addEventListener("input", () => {
    setText(textInput.value);
    w.set_bubble(1);
    changed();
  });
  const RAGE = 4;
  const deal = button("Deal a line", () => {
    w.deal_line(OUTPUT.anim.value === RAGE ? 1 : 0);
    w.set_bubble(1);
    textInput.value = getText();
    changed();
  });
  deal.title = "One of the game's slogans or famous last words; with Rage, a EULA rant";
  lineBox.append(textInput, deal);
  refreshers.push(() => {
    bubbleButtons.forEach((b, i) => b.setAttribute("aria-pressed", String(i === w.get_bubble())));
  });

  // A copy of the module's output buffer. Pointer and length first: taking
  // memory.buffer before a call that grows memory would leave a stale view.
  function outBytes() {
    const ptr = w.out_ptr();
    const len = w.out_len();
    return new Uint8Array(w.memory.buffer, ptr, len).slice();
  }

  function setText(str) {
    const enc = new TextEncoder().encode(str).slice(0, w.inbox_len());
    const ptr = w.inbox_ptr(); // before taking memory.buffer: a call may grow memory
    new Uint8Array(w.memory.buffer, ptr, enc.length).set(enc);
    w.set_text(enc.length);
  }

  function getText() {
    w.get_text();
    return new TextDecoder().decode(outBytes());
  }

  const sizePx = () => Number(OUTPUT.size.names[OUTPUT.size.value]);
  const bgValue = () => [TRANSPARENT, FLOOR, bgColour][OUTPUT.bg.value];

  // ---------------------------------------------------------- the link keeps your choices

  function saveHash() {
    const look = FEATURES.map((f) => {
      const v = w.get_feature(f.id);
      return f.colour && v === w.option_count(f.id) ? w.get_rgb(f.id).toString(16).padStart(6, "0") : String(v);
    });
    const q = new URLSearchParams();
    q.set("look", look.join("."));
    q.set("pic", [OUTPUT.crop.value, OUTPUT.anim.value, OUTPUT.size.value, OUTPUT.bg.value, bgColour.toString(16).padStart(6, "0")].join("."));
    if (w.get_bubble()) q.set("say", getText());
    try {
      history.replaceState(null, "", "#" + q.toString());
    } catch (e) {
      // Browsers limit how often the address can change; the next change catches up.
    }
  }

  // Dragging a colour picker fires many changes a second: update the link
  // once things settle.
  let hashTimer = 0;
  function saveHashSoon() {
    clearTimeout(hashTimer);
    hashTimer = setTimeout(saveHash, 250);
  }

  function loadHash() {
    const q = new URLSearchParams(location.hash.slice(1));
    const look = (q.get("look") || "").split(".");
    const out = (q.get("pic") || "").split(".");
    if (look.length !== FEATURES.length || out.length !== 5) return false;
    FEATURES.forEach((f, i) => {
      const s = look[i];
      if (f.colour && /^[0-9a-f]{6}$/i.test(s)) w.set_rgb(f.id, parseInt(s, 16));
      else if (/^\d+$/.test(s)) w.set_feature(f.id, Number(s));
    });
    ["crop", "anim", "size", "bg"].forEach((k, i) => {
      const v = Number(out[i]);
      if (Number.isInteger(v) && v >= 0 && v < OUTPUT[k].names.length) OUTPUT[k].value = v;
    });
    if (/^[0-9a-f]{6}$/i.test(out[4])) bgColour = parseInt(out[4], 16);
    if (q.has("say")) {
      setText(q.get("say"));
      w.set_bubble(1);
    }
    fitMoves();
    return true;
  }

  // ---------------------------------------------------------- drawing

  // Step `i` of an animation, drawn by the module, onto a square canvas.
  function paint(canvas, anim, i) {
    const size = canvas.width;
    w.render(anim, i, OUTPUT.crop.value, size, bgValue());
    const data = new Uint8ClampedArray(outBytes().buffer);
    canvas.getContext("2d").putImageData(new ImageData(data, size, size), 0, 0);
  }

  // The preview plays the chosen moves, redrawing only when something changes.
  let version = 0;
  let shown = "";
  const started = performance.now();
  function tick(now) {
    const anim = OUTPUT.anim.value;
    const n = w.anim_len(anim);
    let total = 0;
    for (let i = 0; i < n; i++) total += w.anim_delay(anim, i) * 10;
    let t = (now - started) % total;
    let step = 0;
    for (let i = 0; i < n; i++) {
      const d = w.anim_delay(anim, i) * 10;
      if (t < d) { step = i; break; }
      t -= d;
    }
    const key = `${version}/${anim}/${step}`;
    if (key !== shown) {
      // Drawn at the download size, so the preview is exactly the picture.
      const preview = $("preview");
      if (preview.width !== sizePx()) preview.width = preview.height = sizePx();
      paint(preview, anim, step);
      shown = key;
    }
    requestAnimationFrame(tick);
  }

  function changed() {
    version++;
    refreshers.forEach((r) => r());
    saveHashSoon();
    status("");
  }

  // ---------------------------------------------------------- downloads

  function download(blob, name) {
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = name;
    document.body.append(a);
    a.click();
    a.remove();
    setTimeout(() => URL.revokeObjectURL(a.href), 10000);
  }

  $("shuffle").addEventListener("click", () => { w.shuffle(); changed(); });

  // ---------------------------------------------------------- music

  // The game's menu tune, rendered by the module on first use and looped with
  // Web Audio. Off until asked for: browsers allow sound only after a click
  // anyway. Fades as in the game: in over 0.35 s, out over 0.5 s.
  const MUSIC_VOLUME = 0.22;
  let audio = null;
  let gain = null;
  let playing = false;
  function startMusic() {
    if (!audio) {
      audio = new AudioContext();
      w.render_music();
      const samples = new Float32Array(outBytes().buffer);
      const buf = audio.createBuffer(1, samples.length, w.music_rate());
      buf.copyToChannel(samples, 0);
      gain = audio.createGain();
      gain.gain.value = 0;
      gain.connect(audio.destination);
      const src = audio.createBufferSource();
      src.buffer = buf;
      src.loop = true;
      src.connect(gain);
      src.start();
    }
    audio.resume();
    const now = audio.currentTime;
    gain.gain.cancelScheduledValues(now);
    gain.gain.setValueAtTime(gain.gain.value, now);
    gain.gain.linearRampToValueAtTime(MUSIC_VOLUME, now + 0.35);
  }
  function stopMusic() {
    if (!audio) return;
    const now = audio.currentTime;
    gain.gain.cancelScheduledValues(now);
    gain.gain.setValueAtTime(gain.gain.value, now);
    gain.gain.linearRampToValueAtTime(0, now + 0.5);
  }
  $("music").addEventListener("click", () => {
    playing = !playing;
    $("music").setAttribute("aria-pressed", String(playing));
    if (playing) startMusic(); else stopMusic();
  });

  $("png").addEventListener("click", () => {
    const c = document.createElement("canvas");
    c.width = c.height = sizePx();
    paint(c, 0, 0); // standing still, centred
    c.toBlob((blob) => {
      download(blob, `penguinista-${c.width}.png`);
      status(`PNG, ${c.width} x ${c.width}, ${Math.round(blob.size / 1024)} KB`);
    }, "image/png");
  });

  $("gif").addEventListener("click", () => {
    const size = sizePx();
    w.make_gif(OUTPUT.anim.value, OUTPUT.crop.value, size, bgValue());
    const data = outBytes();
    const blob = new Blob([data], { type: "image/gif" });
    const moves = OUTPUT.anim.names[OUTPUT.anim.value].toLowerCase();
    download(blob, `penguinista-${moves}-${size}.gif`);
    status(`GIF, ${size} x ${size}, ${Math.round(blob.size / 1024)} KB`);
  });

  if (!loadHash()) w.shuffle();
  textInput.value = getText();
  changed();
  requestAnimationFrame(tick);
})().catch((e) => {
  document.getElementById("status").textContent = "Couldn't start: " + e;
});
