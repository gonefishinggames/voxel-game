#!/usr/bin/env node
// Firefox WebDriver smoke test for the voxel game web build.
// Usage: node scripts/webcheck-firefox.mjs [url] [screenshot.png]
import { spawn, execSync } from 'node:child_process';
import { writeFileSync, statSync } from 'node:fs';
import { setTimeout as delay } from 'node:timers/promises';

const _args = process.argv.slice(2);
const LOOK = _args.includes('--look');
const _pos = _args.filter(a => a !== '--look');
const URL_TARGET = _pos[0] || 'http://127.0.0.1:8000/';
const SHOT = _pos[1] || '/tmp/webcheck-firefox.png';
const PORT = 4444;
const BASE = `http://127.0.0.1:${PORT}`;

function which(cmd) {
  try { execSync(`which ${cmd}`, { stdio: 'ignore' }); return true; } catch { return false; }
}

async function api(path, { method = 'GET', body } = {}) {
  const res = await fetch(BASE + path, {
    method,
    headers: { 'Content-Type': 'application/json' },
    body: body !== undefined ? JSON.stringify(body) : undefined,
  });
  const text = await res.text();
  let json;
  try { json = JSON.parse(text); } catch { throw new Error(`bad JSON from ${path}: ${text.slice(0, 300)}`); }
  if (json.value === undefined && json.error) throw new Error(`WebDriver error: ${JSON.stringify(json).slice(0, 500)}`);
  return json.value;
}

async function runOnce({ headless, useXvfb }) {
  const args = headless ? ['-headless', '-width', '1280', '-height', '720'] : ['-width', '1280', '-height', '720'];
  const prefs = { 'webgl.force-enabled': true, 'webgl.disabled': false, 'gfx.webrender.software': true };
  const cap = {
    capabilities: {
      alwaysMatch: {
        browserName: 'firefox',
        'moz:firefoxOptions': { args, prefs },
      },
    },
  };

  const cmd = useXvfb ? 'xvfb-run' : 'geckodriver';
  const cmdArgs = useXvfb ? ['-a', 'geckodriver', '--port', String(PORT)] : ['--port', String(PORT)];
  const stderrLines = [];
  const child = spawn(cmd, cmdArgs, { stdio: ['ignore', 'ignore', 'pipe'], detached: true });
  child.stderr.on('data', d => { for (const line of d.toString().split('\n')) if (line.trim()) stderrLines.push(line); });

  let sessionId = null;
  try {
    // wait for geckodriver to accept connections
    let up = false;
    for (let i = 0; i < 100; i++) {
      try { const r = await fetch(BASE + '/status'); if (r.ok) { up = true; break; } } catch {}
      await delay(200);
    }
    if (!up) throw new Error('geckodriver did not come up');

    const session = await api('/session', { method: 'POST', body: cap });
    sessionId = session.sessionId || session.value?.sessionId;
    if (!sessionId) throw new Error('no sessionId in response: ' + JSON.stringify(session).slice(0, 300));

    await api(`/session/${sessionId}/url`, { method: 'POST', body: { url: URL_TARGET } });
    await delay(7000);

    const titleRes = await api(`/session/${sessionId}/execute/sync`, {
      method: 'POST',
      body: { script: 'return [document.title, (document.querySelector("#glcanvas")||{}).width, (document.querySelector("#glcanvas")||{}).height]', args: [] },
    });
    const [title, cw, ch] = titleRes;

    const webglRes = await api(`/session/${sessionId}/execute/sync`, {
      method: 'POST',
      body: { script: 'return !!(document.querySelector("#glcanvas") && document.querySelector("#glcanvas").getContext("webgl2"))', args: [] },
    });
    const webgl2 = !!webglRes;

    await api(`/session/${sessionId}/actions`, {
      method: 'POST',
      body: { actions: [{ type: 'pointer', id: 'mouse', parameters: { pointerType: 'mouse' }, actions: [
        { type: 'pointerMove', duration: 100, origin: 'viewport', x: 640, y: 360 },
        { type: 'pointerDown', button: 0 },
        { type: 'pointerUp', button: 0 },
      ] }] },
    });
    await delay(800);

    const plRes = await api(`/session/${sessionId}/execute/sync`, {
      method: 'POST',
      body: { script: 'const c=document.querySelector("#glcanvas"); return [document.pointerLockElement===c, document.hasFocus()]', args: [] },
    });
    const pointerLock = !!(plRes && plRes[0]);
    const hasFocus = !!(plRes && plRes[1]);

    if (LOOK) {
      await api(`/session/${sessionId}/actions`, {
        method: 'POST',
        body: { actions: [{ type: 'pointer', id: 'mouse', parameters: { pointerType: 'mouse' }, actions: [
          { type: 'pointerMove', duration: 100, origin: 'viewport', x: 640, y: 360 },
          { type: 'pointerMove', duration: 100, origin: 'viewport', x: 760, y: 300 },
          { type: 'pointerMove', duration: 100, origin: 'viewport', x: 880, y: 240 },
        ] }] },
      });
      await delay(500);
    }

    await api(`/session/${sessionId}/actions`, {
      method: 'POST',
      body: { actions: [{ type: 'key', id: 'keyboard', actions: [{ type: 'keyDown', value: 'w' }] }] },
    });
    await delay(1200);
    await api(`/session/${sessionId}/actions`, {
      method: 'POST',
      body: { actions: [{ type: 'key', id: 'keyboard', actions: [{ type: 'keyUp', value: 'w' }] }] },
    });
    await delay(500);

    const shotB64 = await api(`/session/${sessionId}/screenshot`);
    const bytes = Buffer.from(shotB64, 'base64');
    writeFileSync(SHOT, bytes);

    return { title, cw, ch, webgl2, pointerLock, hasFocus, look: LOOK, bytes: bytes.length, stderrLines };
  } finally {
    if (sessionId) { try { await api(`/session/${sessionId}`, { method: 'DELETE' }); } catch {} }
    try { process.kill(-child.pid, 'SIGKILL'); } catch { try { child.kill('SIGKILL'); } catch {} }
  }
}

const hardTimeout = setTimeout(() => { console.error('hard timeout'); process.exit(1); }, 90000);

let exitCode = 1;
try {
  // wait for geckodriver availability (up to 10 min)
  const deadline = Date.now() + 10 * 60 * 1000;
  while (!which('geckodriver')) {
    if (Date.now() > deadline) throw new Error('geckodriver not found after 10 min');
    console.error('waiting for geckodriver...');
    await delay(10000);
  }

  let result = null;
  let mode = 'headless';
  try {
    result = await runOnce({ headless: true, useXvfb: false });
  } catch (err) {
    console.error('headless run failed:', err.message);
    result = null;
  }

  const headlessOk = result && result.webgl2 && result.bytes > 5000;
  if (!headlessOk) {
    console.error('headless run not acceptable, retrying with xvfb...');
    try {
      const r2 = await runOnce({ headless: false, useXvfb: true });
      if (r2.webgl2 && r2.bytes > 5000) { result = r2; mode = 'xvfb'; }
      else if (!result || (r2.bytes > result.bytes)) { result = r2; mode = 'xvfb'; }
    } catch (err) {
      console.error('xvfb run failed:', err.message);
      if (!result) throw err;
    }
  }

  const errLines = (result.stderrLines || []).filter(l => /Uncaught|ReferenceError|WebGL|error/i.test(l)).slice(0, 20);
  console.log('--- webcheck-firefox report ---');
  console.log('url:', URL_TARGET);
  console.log('mode:', mode);
  console.log('title:', result.title);
  console.log('canvas:', `${result.cw}x${result.ch}`);
  console.log('webgl2:', result.webgl2 ? 'yes' : 'no');
  console.log('pointerLock:', result.pointerLock ? 'yes' : 'no');
  if (result.look) console.log('look: yes');
  console.log('screenshot:', SHOT, result.bytes, 'bytes');
  console.log('geckodriver stderr (filtered):');
  for (const l of errLines) console.log('  ', l.slice(0, 300));

  exitCode = (result && result.title && result.bytes > 5000) ? 0 : 1;
} catch (err) {
  console.error('webcheck-firefox error:', err.message);
  exitCode = 1;
} finally {
  clearTimeout(hardTimeout);
}
process.exit(exitCode);
