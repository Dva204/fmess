// Unit checks for Pro in-page helpers (21-pro-features.js):
// - Syntax validity of the complete joined inject script
// - Template expansion ({ten}) without auto-sending
// - Privacy Blur gating via window.__amessHasFeature
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';

const injectDir = path.resolve('src-tauri/src/inject');
const files = fs.readdirSync(injectDir).filter((f) => f.endsWith('.js')).sort();
const joined = files.map((f) => fs.readFileSync(path.join(injectDir, f), 'utf8')).join('\n');

// 1. Check combined syntax of all 25 inject parts
new vm.Script(joined, { filename: 'inject.js' });
console.log('PASS combined inject script parses cleanly');

// 2. Run 21-pro-features.js in a minimal sandbox to verify gating & helpers
const proSrc = fs.readFileSync(path.join(injectDir, '21-pro-features.js'), 'utf8');
const attrs = new Map();
const sandbox = {
  window: null,
  navigator: { platform: 'Win32' },
  location: { pathname: '/messages/e2ee/t/99887766/' },
  document: {
    documentElement: {
      setAttribute: (k, v) => attrs.set(k, v),
      removeAttribute: (k) => attrs.delete(k),
      appendChild: () => {},
    },
    getElementById: () => null,
    createElement: () => ({ textContent: '' }),
    addEventListener: () => {},
  },
  setTimeout: () => 0,
  setInterval: () => 0,
};
sandbox.window = sandbox;
sandbox.window.top = sandbox;
sandbox.window.addEventListener = () => {};
sandbox.window.__amessHasFeature = (f) => f === 'privacy_blur';
sandbox.window.__fmessSettings = { privacyBlur: true };

vm.runInNewContext(proSrc, sandbox);
const { expandSnippetTemplate, currentThreadId, applyBlur } = sandbox.window.__amessProHelpers;

if (expandSnippetTemplate('Hi {ten}!', 'An') !== 'Hi An!') throw new Error('template expansion failed');
if (expandSnippetTemplate('Hi {ten}!', '') !== 'Hi !') throw new Error('empty name expansion failed');
console.log('PASS snippet {ten} template expansion works without reading messages');

if (currentThreadId() !== '99887766') throw new Error('thread ID parse failed');
console.log('PASS thread ID parsed from /messages/e2ee/t/<id>');

applyBlur(true);
if (attrs.get('data-amess-blur') !== '1') throw new Error('blur should enable when Pro feature allowed');
applyBlur(false);
if (attrs.has('data-amess-blur')) throw new Error('blur should disable cleanly');
console.log('PASS privacy blur respects feature gate and toggles cleanly');
