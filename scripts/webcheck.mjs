#!/usr/bin/env node
// Headless browser smoke test for the voxel game web build.
// Usage: node scripts/webcheck.mjs [url] [screenshot.png] [--gpu] [--hold-ms=N] [--cpu-throttle=N] [--width=W] [--height=H] [--require-no-errors]
import { spawn } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';

const args = process.argv.slice(2);
const positional = [];
let requireNoErrors = false;
let gpu = false;
let holdMs = 0;
let cpuThrottle = 0;
let mobile = false;
let width = 1280;
let height = 720;
for (const a of args) {
  if (a === '--require-no-errors') { requireNoErrors = true; continue; }
  if (a === '--gpu') { gpu = true; continue; }
  if (a === '--mobile') { mobile = true; continue; }
  if (a.startsWith('--hold-ms=')) { holdMs = parseInt(a.slice('--hold-ms='.length), 10) || 0; continue; }
  if (a.startsWith('--cpu-throttle=')) {
    const n = parseInt(a.slice('--cpu-throttle='.length), 10);
    if (!Number.isInteger(n) || n < 0) { console.error('invalid --cpu-throttle value'); process.exit(1); }
    cpuThrottle = n; continue;
  }
  if (a.startsWith('--width=')) { width = parseInt(a.slice('--width='.length), 10) || 1280; continue; }
  if (a.startsWith('--height=')) { height = parseInt(a.slice('--height='.length), 10) || 720; continue; }
  if (a.startsWith('--')) { console.error('unknown flag:', a); process.exit(1); }
  positional.push(a);
}
const URL_TARGET = positional[0] || 'http://127.0.0.1:8000/';
const SHOT = positional[1] || '/tmp/webcheck.png';

const gpuFlags = gpu
  ? ['--enable-gpu', '--use-gl=angle', '--use-angle=gl-egl', '--disable-software-rasterizer']
  : ['--disable-gpu', '--enable-unsafe-swiftshader', '--use-gl=angle', '--use-angle=swiftshader'];

const userDataDir = mkdtempSync(join(tmpdir(), 'webcheck-'));
const chromium = spawn('chromium', [
  '--headless=new', '--no-sandbox',
  ...gpuFlags,
  '--remote-debugging-port=9333', `--window-size=${width},${height}`,
  `--user-data-dir=${userDataDir}`,
], { stdio: 'ignore', detached: true });

let exitCode = 1;
let ws = null;
let msgId = 0;
const pending = new Map();
const consoleErrors = [];
const startupLines = [];
let loadFired = false;
let loadResolve;
const loadPromise = new Promise(r => { loadResolve = r; });

function send(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++msgId;
    pending.set(id, { resolve, reject });
    ws.send(JSON.stringify({ id, method, params }));
  });
}

function killChromium() {
  try { process.kill(-chromium.pid, 'SIGKILL'); } catch { try { chromium.kill('SIGKILL'); } catch {} }
}

const hardTimeout = setTimeout(() => { console.error('hard timeout'); killChromium(); process.exit(1); }, 15000 + 30000);

try {
  let target = null;
  for (let i = 0; i < 100; i++) {
    try {
      const res = await fetch('http://127.0.0.1:9333/json/list');
      const list = await res.json();
      target = list.find(t => t.type === 'page');
      if (target) break;
    } catch {}
    await delay(100);
  }
  if (!target) throw new Error('chromium page target not found');

  ws = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((res, rej) => { ws.onopen = res; ws.onerror = rej; });

  ws.onmessage = (ev) => {
    const msg = JSON.parse(ev.data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      msg.error ? reject(new Error(JSON.stringify(msg.error))) : resolve(msg.result);
      return;
    }
    if (msg.method === 'Page.loadEventFired') { loadFired = true; loadResolve(); }
    if (msg.method === 'Runtime.consoleAPICalled') {
      const args = (msg.params.args || []).map(a => a.value ?? a.description ?? '').join(' ');
      const text = `${msg.params.type}: ${args}`;
      if (msg.params.type === 'error' || msg.params.type === 'assert') consoleErrors.push(text);
      if (/startup:/i.test(text)) startupLines.push(text);
    }
    if (msg.method === 'Runtime.exceptionThrown') {
      const d = msg.params.exceptionDetails;
      const text = `exception: ${d.exception?.description || d.text || 'unknown'}`;
      consoleErrors.push(text);
    }
    if (msg.method === 'Log.entryAdded') {
      const e = msg.params.entry;
      const text = `log(${e.level}): ${e.text}`;
      if (e.level === 'error') consoleErrors.push(text);
      if (/startup:/i.test(e.text || '')) startupLines.push(text);
    }
  };

  await send('Page.enable');
  await send('Runtime.enable');
  await send('Log.enable');

  if (mobile) {
    await send('Emulation.setDeviceMetricsOverride', {
      width, height, deviceScaleFactor: 3, mobile: true,
      screenOrientation: { type: height >= width ? 'portraitPrimary' : 'landscapePrimary', angle: 0 },
    });
    await send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
  }

  if (cpuThrottle > 0) {
    await send('Emulation.setCPUThrottlingRate', { rate: cpuThrottle });
  }

  await send('Page.navigate', { url: URL_TARGET });
  const navDeadline = Date.now() + 15000;
  while (!loadFired && Date.now() < navDeadline) await delay(100);
  if (!loadFired) throw new Error('load event not fired');
  await delay(6000);

  const canvasRes = await send('Runtime.evaluate', {
    expression: '(() => { const c = document.querySelector("#glcanvas"); return c ? JSON.stringify({w: c.width, h: c.height, title: document.title}) : null; })()',
    returnByValue: true,
  });
  const canvasInfo = canvasRes.result?.value ? JSON.parse(canvasRes.result.value) : null;

  const shots = [];
  let pointerLock = false;

  async function captureShot(path) {
    const shot = await send('Page.captureScreenshot', { format: 'png' });
    const bytes = Buffer.from(shot.data, 'base64');
    writeFileSync(path, bytes);
    shots.push({ path, bytes: bytes.length });
  }

  async function touch(type, x, y, id = 1) {
    const touchPoints = type === 'touchEnd' ? [] : [{ x, y, id, radiusX: 5, radiusY: 5, force: 1 }];
    await send('Input.dispatchTouchEvent', { type, touchPoints });
  }

  if (!mobile) {
    const cx = Math.floor(width / 2);
    const cy = Math.floor(height / 2);

    await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: cx, y: cy, button: 'left', clickCount: 1 });
    await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: cx, y: cy, button: 'left', clickCount: 1 });
    await delay(700);

    const plRes = await send('Runtime.evaluate', {
      expression: '(() => { const c = document.querySelector("#glcanvas"); return document.pointerLockElement === c; })()',
      returnByValue: true,
    });
    pointerLock = !!plRes.result?.value;

    if (holdMs > 0) {
      await send('Input.dispatchMouseEvent', { type: 'mousePressed', x: cx, y: cy, button: 'left', clickCount: 1 });
      await delay(holdMs);
      await send('Input.dispatchMouseEvent', { type: 'mouseReleased', x: cx, y: cy, button: 'left', clickCount: 1 });
      await delay(200);
    }

    await send('Input.dispatchKeyEvent', { type: 'keyDown', key: 'w', code: 'KeyW', windowsVirtualKeyCode: 87, nativeVirtualKeyCode: 87 });
    await delay(1500);
    await send('Input.dispatchKeyEvent', { type: 'keyUp', key: 'w', code: 'KeyW', windowsVirtualKeyCode: 87, nativeVirtualKeyCode: 87 });
    await delay(500);

    await captureShot(SHOT);
  } else {
    const minDim = Math.min(width, height);
    const margin = 24;
    const r = Math.max(48, Math.min(96, minDim * 0.16));
    const joy = { x: margin + r, y: height - margin - r };
    const br = Math.max(30, Math.min(56, minDim * 0.10)) * 1.25;
    const brk = { x: width - margin - br, y: height - margin - br };
    const place = { x: brk.x - 2.6 * br, y: brk.y };
    const jump = { x: brk.x, y: brk.y - (br + 0.75 * br + 12) };

    const shotBase = SHOT.replace(/\.[^.]+$/, '');

    // Start tap at screen center
    await touch('touchStart', Math.floor(width / 2), Math.floor(height / 2));
    await touch('touchEnd', Math.floor(width / 2), Math.floor(height / 2));
    await delay(500);
    await captureShot(`${shotBase}-start.png`);

    // Joystick hold
    await touch('touchStart', joy.x, joy.y);
    for (let i = 1; i <= 3; i++) {
      await touch('touchMove', joy.x, joy.y - r * 0.85 * (i / 3));
      await delay(100);
    }
    await delay(1500);
    await touch('touchEnd', joy.x, joy.y - r * 0.85);
    await captureShot(`${shotBase}-move.png`);

    // Look drag
    const lookX = width * 0.75, lookY = height * 0.42;
    await touch('touchStart', lookX, lookY);
    for (let i = 1; i <= 5; i++) {
      await touch('touchMove', lookX + width * 0.06 * i, lookY);
      await delay(50);
    }
    await touch('touchEnd', lookX + width * 0.06 * 5, lookY);
    await delay(300);
    await captureShot(`${shotBase}-look.png`);

    // Break hold
    await touch('touchStart', brk.x, brk.y);
    await delay(800);
    await touch('touchEnd', brk.x, brk.y);
    await delay(300);
    await captureShot(`${shotBase}-break.png`);
  }

  const titleRes = await send('Runtime.evaluate', { expression: 'document.title', returnByValue: true });
  const finalTitle = titleRes.result?.value ?? '(none)';

  const uniq = [...new Set(consoleErrors)];
  console.log('--- webcheck report ---');
  console.log('url:', URL_TARGET);
  if (mobile) console.log('mobile: yes');
  if (cpuThrottle > 0) console.log('cpuThrottle:', cpuThrottle);
  console.log('title:', canvasInfo?.title ?? '(none)');
  console.log('final title:', finalTitle);
  console.log('canvas:', canvasInfo ? `${canvasInfo.w}x${canvasInfo.h}` : 'MISSING');
  if (!mobile) console.log('pointerLock:', pointerLock ? 'yes' : 'no');
  for (const s of shots) console.log('screenshot:', s.path, s.bytes, 'bytes');
  console.log('console errors/exceptions (' + uniq.length + '):');
  for (const line of uniq.slice(0, 10)) console.log('  ', line.slice(0, 300));
  for (const line of startupLines.slice(0, 10)) console.log('  ', line.slice(0, 300));

  const fpsMatch = finalTitle.match(/(\d+(?:\.\d+)?)\s*fps/i);
  const fps = fpsMatch ? parseFloat(fpsMatch[1]) : NaN;
  const allShotsOk = shots.length > 0 && shots.every(s => s.bytes > 5000);
  const fpsOk = !mobile || fps >= 20;
  const ok = loadFired && canvasInfo && allShotsOk && fpsOk;
  const hasUncaught = uniq.some(l => /exception|Uncaught/i.test(l));
  if (requireNoErrors && hasUncaught) { console.log('FAIL: --require-no-errors'); exitCode = 2; }
  else if (mobile && hasUncaught) { console.log('FAIL: uncaught exceptions'); exitCode = 1; }
  else exitCode = ok ? 0 : 1;
} catch (err) {
  console.error('webcheck error:', err.message);
  exitCode = 1;
} finally {
  clearTimeout(hardTimeout);
  try { ws && ws.close(); } catch {}
  killChromium();
}
process.exit(exitCode);
