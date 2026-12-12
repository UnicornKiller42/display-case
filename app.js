// Display Case: page glue. The watch, the case and the window projection
// are built in Rust (display_case.wasm); this file feeds it time, your eye
// position and camera frames, and hands the triangles to WebGL.
"use strict";

const NEUTRAL = { x: 0, y: 0, z: 3.2 };   // eye position in screen units
const LIMIT = { x: 2.8, y: 1.8, zmin: 1.6, zmax: 6.0 };

const state = {
  mode: "drag",          // drag | camera | tilt
  eye: { ...NEUTRAL },
  target: { ...NEUTRAL },
  sway: true,            // gentle demo sway until the first touch
  camera: "off",         // off | asking | on | denied
  face: null,            // { x, y, size, score } in frame fractions
  faceSeenAt: 0,
  faceRef: 0,
  faceYRef: 0.4,
  trackFrames: 0,
  facesFound: 0,
  flip: 0,               // 0 = dial toward you, 1 = caseback toward you
  flipTarget: 0,
  speed: 1,              // 1, 0.25, or 0 (paused)
  watchSecs: null,       // movement time, seconds of the day
  secs: 0,
  angles: [],
  fps: 0,
  ready: false,
  error: "",
};
window.dcState = state;

const $ = (id) => document.getElementById(id);
const canvas = $("view");
let wasm = null, gl = null, prog = null, buf = null;

// ---------- ASCII panels ----------
function charWidth() {
  const s = document.createElement("span");
  s.textContent = "0000000000";
  s.style.visibility = "hidden";
  $("top").appendChild(s);
  const w = s.getBoundingClientRect().width / 10;
  s.remove();
  return w || 8;
}
const esc = (t) => t.replace(/[&<>]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;" }[c]));
// a row is a list of parts: plain strings, or {b: id, t: label}, or {c: cls, t: text}
function row(parts, cols, right) {
  let plain = 0, html = "";
  for (const p of parts) {
    if (typeof p === "string") { plain += p.length; html += esc(p); }
    else if (p.b) {
      plain += p.t.length;
      const cls = p.on ? ' class="on"' : "";
      const pressed = "on" in p ? ` aria-pressed="${p.on ? "true" : "false"}"` : "";
      html += `<button id="${p.b}"${cls}${pressed}${p.off ? " disabled" : ""}>${esc(p.t)}</button>`;
    }
    else { plain += p.t.length; html += `<span class="${p.c}">${esc(p.t)}</span>`; }
  }
  const inner = cols - 4;
  if (right) {
    const gap = inner - plain - right.length;
    if (gap >= 1) { html += " ".repeat(gap) + `<span class="hi" id="clock">${esc(right)}</span>`; plain += gap + right.length; }
  }
  if (plain < inner) html += " ".repeat(inner - plain);
  return "| " + html + " |";
}
const rule = (cols) => "+" + "-".repeat(Math.max(2, cols - 2)) + "+";

let COLS = 60;
function clockText() {
  const d = new Date();
  const p = (n) => String(n).padStart(2, "0");
  return `${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
}
const FLIP_SECS = 2.6;     // a full turn takes this long
function statusText() {
  if (state.error) return state.error;
  if (state.flipTarget && state.mode === "drag") return COLS < 62 ? "the back: drag to look around" : "the see-through back: drag the glass to look around";
  if (state.mode === "camera") {
    if (state.camera === "asking") return "camera: waiting for your permission...";
    if (performance.now() - state.faceSeenAt < 800) return "camera: on . following your face";
    return "camera: on . looking for your face (face the screen, light on your face)";
  }
  if (state.mode === "tilt") return "tilt: on . tilt the phone to look around";
  const touch = matchMedia("(pointer: coarse)").matches;
  if (COLS < 62) return touch ? "drag to look around . double-tap: center" : "drag to look around";
  return touch ? "drag the glass to look around . double-tap to center" : "drag the glass to look around . double-click to center";
}
function drawPanels(force) {
  const top = $("top"), bottom = $("bottom");
  const focused = document.activeElement && document.activeElement.id;
  const cw = charWidth();
  const cols = Math.max(30, Math.floor((top.clientWidth - 12) / cw));
  COLS = cols;
  const narrow = cols < 62;
  top.innerHTML = [
    rule(cols),
    row([{ c: "hi", t: "DISPLAY CASE" }], cols, clockText()),
    row([narrow ? "A watch behind glass. Move to look around." : "A watch behind glass. Move your head (or drag) to look around its sides."], cols),
    rule(cols),
  ].join("\n");
  const turn = { b: "btn-flip", t: "[ TURN IT OVER ]" };
  const speeds = [
    { b: "btn-1x", t: "[ 1x ]", speed: 1 },
    { b: "btn-quarter", t: "[ 0.25x ]", speed: 0.25 },
    { b: "btn-pause", t: "[ PAUSE ]", speed: 0 },
  ];
  const camLabel = state.mode === "camera" ? "[ Stop camera ]" : "[ Use camera to look around ]";
  const cam = { b: "btn-cam", t: camLabel, off: state.camera === "asking" };
  const items = [
    turn,
    ...speeds.map((s) => ({ b: s.b, t: s.t, on: state.speed === s.speed })),
    cam,
    { b: "btn-reset", t: "[ Center ]" },
  ];
  if (hasTilt()) items.push({ b: "btn-tilt", t: state.mode === "tilt" ? "[ Stop tilt ]" : "[ Use tilt ]" });
  // fill rows from the left; start a new row when the next button does not fit
  const btnRows = [];
  let cur = [], used = 0;
  for (const it of items) {
    const w = it.t.length + (cur.length ? 2 : 0);
    if (cur.length && used + w > cols - 4) { btnRows.push(row(cur, cols)); cur = []; used = 0; }
    if (cur.length) { cur.push("  "); used += 2; }
    cur.push(it); used += it.t.length;
  }
  if (cur.length) btnRows.push(row(cur, cols));
  bottom.innerHTML = [
    rule(cols),
    ...btnRows,
    row([{ c: "hi", t: speedStatus(state.speed).slice(0, cols - 4) }], cols),
    row([{ c: "dim", t: statusText().slice(0, cols - 4) }], cols),
    row([{ c: "dim", t: "Video stays on this device. Nothing is uploaded." .slice(0, cols - 4) }], cols),
    rule(cols),
  ].join("\n");
  $("btn-flip").onclick = turnOver;
  $("btn-1x").onclick = () => setSpeed(1);
  $("btn-quarter").onclick = () => setSpeed(0.25);
  $("btn-pause").onclick = () => setSpeed(0);
  $("btn-cam").onclick = toggleCamera;
  $("btn-reset").onclick = recenter;
  if ($("btn-tilt")) $("btn-tilt").onclick = toggleTilt;
  if (focused && focused.startsWith("btn-") && $(focused) && document.activeElement !== $(focused)) $(focused).focus();
}
function turnOver() { state.flipTarget = state.flipTarget ? 0 : 1; }
function setSpeed(speed) {
  state.speed = speed;
  lastPanel = "";
  refreshPanels();
}
let lastPanel = "";
function refreshPanels() {
  const key = statusText() + state.mode + state.camera + COLS + state.flipTarget + state.speed;
  if (key !== lastPanel) { lastPanel = key; drawPanels(); }
  const c = $("clock"); const t = clockText();
  if (c && c.textContent !== t) c.textContent = t;
}

// ---------- input: drag ----------
let dragging = null;
canvas.addEventListener("pointerdown", (e) => {
  stopSway();
  dragging = { x: e.clientX, y: e.clientY, tx: state.target.x, ty: state.target.y };
  canvas.setPointerCapture(e.pointerId);
  canvas.classList.add("drag");
});
canvas.addEventListener("pointermove", (e) => {
  if (!dragging || state.mode === "camera") return;
  const r = canvas.getBoundingClientRect();
  const k = 2 / r.height;              // screen units per pixel
  // drag left = peek from the right, like turning a box in your hands
  state.target.x = clamp(dragging.tx - (e.clientX - dragging.x) * k * 1.6, -LIMIT.x, LIMIT.x);
  state.target.y = clamp(dragging.ty + (e.clientY - dragging.y) * k * 1.6, -LIMIT.y, LIMIT.y);
});
const endDrag = () => { dragging = null; canvas.classList.remove("drag"); };
canvas.addEventListener("pointerup", endDrag);
canvas.addEventListener("pointercancel", endDrag);
canvas.addEventListener("dblclick", recenter);
canvas.addEventListener("wheel", (e) => {
  e.preventDefault(); stopSway();
  state.target.z = clamp(state.target.z * (1 + e.deltaY * 0.001), LIMIT.zmin, LIMIT.zmax);
}, { passive: false });
window.addEventListener("keydown", (e) => {
  const s = 0.25;
  const m = { ArrowLeft: [-s, 0], ArrowRight: [s, 0], ArrowUp: [0, s], ArrowDown: [0, -s] }[e.key];
  if (m) { stopSway(); state.target.x = clamp(state.target.x + m[0], -LIMIT.x, LIMIT.x); state.target.y = clamp(state.target.y + m[1], -LIMIT.y, LIMIT.y); e.preventDefault(); }
  if (e.key === "c" || e.key === "0") recenter();
});
function recenter() { stopSway(); state.target = { ...NEUTRAL }; state.faceRef = 0; }
function stopSway() { state.sway = false; }
const clamp = (v, a, b) => Math.min(b, Math.max(a, v));

// ---------- input: tilt ----------
function hasTilt() { return "DeviceOrientationEvent" in window && matchMedia("(pointer: coarse)").matches; }
let tiltBase = null;
function onTilt(e) {
  if (state.mode !== "tilt" || e.beta == null) return;
  if (!tiltBase) tiltBase = { b: e.beta, g: e.gamma };
  state.target.x = clamp((e.gamma - tiltBase.g) / 25 * LIMIT.x, -LIMIT.x, LIMIT.x);
  state.target.y = clamp((e.beta - tiltBase.b) / 25 * LIMIT.y, -LIMIT.y, LIMIT.y);
}
async function toggleTilt() {
  stopSway();
  if (state.mode === "tilt") { state.mode = "drag"; recenter(); return; }
  try {
    if (typeof DeviceOrientationEvent.requestPermission === "function") {
      const r = await DeviceOrientationEvent.requestPermission();
      if (r !== "granted") { state.error = "tilt: not allowed. Drag instead."; return; }
    }
    if (state.mode === "camera") stopCamera();
    tiltBase = null; state.error = ""; state.mode = "tilt";
    window.addEventListener("deviceorientation", onTilt);
  } catch (err) { state.error = "tilt: not available. Drag instead."; }
}

// ---------- input: camera ----------
const video = $("cam");
const grab = document.createElement("canvas");
const FW = 320, FH = 240;
grab.width = FW; grab.height = FH;
const gctx = grab.getContext("2d", { willReadFrequently: true });
let stream = null, preview = null, pctx = null, lastScan = 0;

async function toggleCamera() {
  stopSway();
  if (state.mode === "camera") { stopCamera(); recenter(); return; }
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    state.error = "camera: not available in this browser. Drag instead."; return;
  }
  state.error = ""; state.camera = "asking"; state.mode = "camera";
  try {
    stream = await navigator.mediaDevices.getUserMedia({ video: { width: { ideal: 640 }, height: { ideal: 480 }, facingMode: "user" }, audio: false });
    video.srcObject = stream;
    await video.play();
    state.camera = "on"; state.faceRef = 0; state.faceSeenAt = 0;
    showPreview(true);
  } catch (err) {
    state.camera = "denied"; state.mode = "drag";
    state.error = "camera: " + (err && err.name === "NotAllowedError" ? "not allowed" : "not available") + ". Drag instead.";
  }
}
function stopCamera() {
  if (stream) stream.getTracks().forEach((t) => t.stop());
  stream = null; video.srcObject = null;
  state.mode = "drag"; state.camera = "off"; state.face = null;
  showPreview(false);
}
function showPreview(on) {
  if (on && !preview) {
    preview = document.createElement("canvas");
    preview.id = "preview"; preview.width = 160; preview.height = 120;
    Object.assign(preview.style, { position: "absolute", right: "8px", bottom: "8px", width: "128px", height: "96px", border: "1px dashed #4f8a58", opacity: "0.85" });
    $("stage").appendChild(preview);
    pctx = preview.getContext("2d");
  }
  if (!on && preview) { preview.remove(); preview = null; pctx = null; }
}
function scanCamera(now) {
  if (state.camera !== "on" || !wasm || video.readyState < 2) return;
  if (now - lastScan < 50) return;      // about 20 looks a second
  lastScan = now;
  const vw = video.videoWidth || FW, vh = video.videoHeight || FH;
  // keep the frame's shape, fit into FW x FH
  const s = Math.min(FW / vw, FH / vh);
  const w = Math.round(vw * s), h = Math.round(vh * s);
  gctx.drawImage(video, 0, 0, w, h);
  const img = gctx.getImageData(0, 0, w, h);
  const ptr = wasm.dc_input(img.data.length);
  new Uint8Array(wasm.memory.buffer, ptr, img.data.length).set(img.data);
  const found = wasm.dc_find_face(w, h);
  state.trackFrames++;
  const f = new Float32Array(wasm.memory.buffer, wasm.dc_face(), 8);
  if (found) {
    state.facesFound++;
    state.face = { x: f[1], y: f[2], size: f[3], score: f[4] };
    state.faceSeenAt = now;
    if (!state.faceRef) { state.faceRef = f[3]; state.faceYRef = f[2]; }
    state.faceYRef += (f[2] - state.faceYRef) * 0.002;
    state.faceRef += (f[3] - state.faceRef) * 0.002;   // slowly re-learn the resting distance
    // the camera sees you mirrored: moving to your right moves you left in the frame
    const aspect = canvas.clientWidth / Math.max(1, canvas.clientHeight);
    state.target.x = clamp((0.5 - f[1]) * 2 * aspect * 2.2, -LIMIT.x, LIMIT.x);
    state.target.y = clamp((state.faceYRef - f[2]) * 2 * 2.4, -LIMIT.y, LIMIT.y);
    state.target.z = clamp(NEUTRAL.z * state.faceRef / f[3], LIMIT.zmin, LIMIT.zmax);
  }
  if (pctx) {
    pctx.save();
    pctx.translate(160, 0); pctx.scale(-1, 1);       // mirror, like a mirror
    pctx.drawImage(video, 0, 0, 160, 120);
    pctx.restore();
    if (found && now - state.faceSeenAt < 200) {
      const fx = (1 - f[1]) * 160, fy = f[2] * 120, fs = f[3] * 120;
      pctx.strokeStyle = "#9fe3a8"; pctx.lineWidth = 2;
      pctx.strokeRect(fx - fs / 2, fy - fs / 2, fs, fs);
    }
  }
}

// ---------- rendering ----------
const VS = `attribute vec4 p; attribute vec4 c; varying vec4 v; void main(){ gl_Position = p; v = c; }`;
const FS = `precision mediump float; varying vec4 v; void main(){ gl_FragColor = v; }`;
function setupGL() {
  gl = canvas.getContext("webgl", { antialias: true, alpha: false }) || canvas.getContext("experimental-webgl");
  if (!gl) return false;
  const sh = (t, s) => { const o = gl.createShader(t); gl.shaderSource(o, s); gl.compileShader(o); return o; };
  prog = gl.createProgram();
  gl.attachShader(prog, sh(gl.VERTEX_SHADER, VS));
  gl.attachShader(prog, sh(gl.FRAGMENT_SHADER, FS));
  gl.linkProgram(prog);
  gl.useProgram(prog);
  buf = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, buf);
  const lp = gl.getAttribLocation(prog, "p"), lc = gl.getAttribLocation(prog, "c");
  gl.enableVertexAttribArray(lp); gl.enableVertexAttribArray(lc);
  gl.vertexAttribPointer(lp, 4, gl.FLOAT, false, 32, 0);
  gl.vertexAttribPointer(lc, 4, gl.FLOAT, false, 32, 16);
  gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);
  return true;
}
function drawList(ptr, count, mode) {
  if (!count) return;
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(wasm.memory.buffer, ptr, count * 8), gl.DYNAMIC_DRAW);
  gl.drawArrays(mode, 0, count);
}
function resize() {
  const dpr = Math.min(window.devicePixelRatio || 1, 2);
  const w = Math.max(1, Math.round(canvas.clientWidth * dpr)), h = Math.max(1, Math.round(canvas.clientHeight * dpr));
  if (canvas.width !== w || canvas.height !== h) { canvas.width = w; canvas.height = h; }
}
function localSeconds() {
  const d = new Date();
  return d.getHours() * 3600 + d.getMinutes() * 60 + d.getSeconds() + d.getMilliseconds() / 1000;
}

let last = performance.now(), frames = 0, fpsT = last;
function tick(now) {
  const dt = Math.min(0.1, (now - last) / 1000); last = now;
  resize();
  scanCamera(now);
  if (state.sway) {
    const t = now / 1000;
    state.target.x = Math.sin(t * 0.7) * 1.4;
    state.target.y = Math.sin(t * 0.45) * 0.5;
  }
  const k = 1 - Math.exp(-dt * (state.mode === "camera" ? 9 : 12));
  for (const a of ["x", "y", "z"]) state.eye[a] += (state.target[a] - state.eye[a]) * k;
  if (state.watchSecs == null) state.watchSecs = localSeconds();
  state.watchSecs = advanceWatchTime(state.watchSecs, dt, state.speed);
  state.secs = state.watchSecs;
  const step = dt / FLIP_SECS;
  state.flip += clamp(state.flipTarget - state.flip, -step, step);
  wasm.dc_frame(canvas.width, canvas.height, state.eye.x, state.eye.y, state.eye.z, state.secs, state.flip);
  state.angles = Array.from(new Float32Array(wasm.memory.buffer, wasm.dc_info(), 5));
  gl.viewport(0, 0, canvas.width, canvas.height);
  gl.clearColor(0.02, 0.03, 0.025, 1);
  gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
  gl.enable(gl.DEPTH_TEST); gl.depthMask(true); gl.disable(gl.BLEND);
  drawList(wasm.dc_tris(), wasm.dc_tris_len(), gl.TRIANGLES);
  drawList(wasm.dc_lines(), wasm.dc_lines_len(), gl.LINES);
  gl.enable(gl.BLEND); gl.depthMask(false);
  drawList(wasm.dc_glass(), wasm.dc_glass_len(), gl.TRIANGLES);
  frames++;
  if (now - fpsT > 1000) { state.fps = frames * 1000 / (now - fpsT); frames = 0; fpsT = now; }
  refreshPanels();
  requestAnimationFrame(tick);
}

function fail(msg) {
  state.error = msg;
  const n = $("noscript"); n.hidden = false;
  n.textContent = "+------------------------------+\n| " + msg.padEnd(28).slice(0, 28) + " |\n+------------------------------+";
  drawPanels();
}

async function start() {
  drawPanels();
  window.addEventListener("resize", () => { lastPanel = ""; refreshPanels(); });
  if (!setupGL()) return fail("This browser has no WebGL.");
  try {
    const bytes = await (await fetch("display_case.wasm")).arrayBuffer();
    const { instance } = await WebAssembly.instantiate(bytes, {});
    wasm = instance.exports;
  } catch (e) { return fail("Could not load the watch."); }
  // face model for the camera mode (local file, loaded once)
  fetch("assets/facefinder").then((r) => r.arrayBuffer()).then((ab) => {
    const u = new Uint8Array(ab);
    const ptr = wasm.dc_input(u.length);
    new Uint8Array(wasm.memory.buffer, ptr, u.length).set(u);
    state.facesReady = wasm.dc_load_faces(u.length) === 1;
  }).catch(() => { state.facesReady = false; });
  state.ready = true;
  requestAnimationFrame(tick);
}
start();
