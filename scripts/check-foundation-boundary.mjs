import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';

const readJson = async (path) => JSON.parse(await readFile(new URL(path, import.meta.url), 'utf8'));
const config = await readJson('../src-tauri/tauri.conf.json');
const capability = await readJson('../src-tauri/capabilities/foundation-main.json');

assert.equal(config.app.withGlobalTauri, false, 'Do not expose a global privileged API.');
assert.deepEqual(config.app.security.capabilities, ['foundation-main']);
assert.deepEqual(capability.windows, ['main']);
assert.deepEqual(capability.permissions, ['allow-foundation-status', 'allow-read-settings', 'allow-save-settings', 'allow-history-status', 'allow-delete-all-history', 'allow-set-aside-history', 'allow-capture-status', 'allow-set-capture', 'allow-list-history', 'allow-read-item-text', 'allow-copy-item', 'allow-delete-item', 'allow-list-exclusions', 'allow-set-exclusion', 'allow-list-private', 'allow-read-private-text', 'allow-copy-private', 'allow-paste-target', 'allow-paste-item', 'allow-retention', 'allow-set-pinned', 'allow-item-thumbnail', 'allow-update-item', 'allow-item-files', 'allow-edit-item-text', 'allow-delete-items', 'allow-undo-delete', 'allow-pin-items', 'allow-collections', 'allow-set-in-collection', 'allow-summon-shortcut', 'allow-launch-at-login', 'allow-create-backup', 'allow-restore-backup', 'allow-other-history'], 'The main window may expose only the reviewed command set.');
assert.equal(capability.remote, undefined, 'No remote origin may receive native authority.');
assert.equal(config.app.windows.length, 1);
assert.equal(config.app.windows[0].label, 'main');
assert.equal(config.app.windows[0].url, undefined, 'The window must load bundled assets.');
assert.equal(config.app.windows[0].visible, false, 'The window stays hidden until the single-instance check passes.');
assert.equal(config.bundle.active, false, 'This slice does not publish an installer.');

const directives = new Map(config.app.security.csp.split(';').map((rule) => {
  const [name, ...values] = rule.trim().split(/\s+/);
  return [name, values];
}));
assert.deepEqual(directives.get('script-src'), ["'self'"], 'Release scripts must be bundled and inert.');
assert.deepEqual(directives.get('connect-src'), ['ipc:', 'http://ipc.localhost'], 'No external release connections.');
for (const name of ['object-src', 'frame-src', 'base-uri', 'form-action']) {
  assert.deepEqual(directives.get(name), ["'none'"]);
}

// Clipboard content is rendered as text only (threat T03, #76).
const { readdir } = await import('node:fs/promises');
for (const name of await readdir(new URL('../src/', import.meta.url))) {
  if (!/\.(tsx?|jsx?)$/.test(name)) continue;
  const source = await readFile(new URL(`../src/${name}`, import.meta.url), 'utf8');
  for (const sink of ['dangerouslySetInnerHTML', 'innerHTML', 'outerHTML', 'insertAdjacentHTML', 'document.write', 'eval(', 'new Function(']) {
    assert.ok(!source.includes(sink), `src/${name} must not use ${sink}; render clipboard content as text.`);
  }
}

console.log('Foundation boundary: one local window, reviewed app commands only, no external connections or plugin capabilities, no HTML sinks.');
