// Fails if any shipped target could link a SQLite that is not SQLCipher, or
// links more than one SQLite (ADR 0004: no silent plaintext fallback).
// Usage: node scripts/check-storage-deps.mjs [--offline]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';

const offline = process.argv.includes('--offline') ? ['--offline'] : [];
const targets = { 'aarch64-apple-darwin': 'bundled-sqlcipher', 'x86_64-apple-darwin': 'bundled-sqlcipher', 'x86_64-pc-windows-msvc': 'bundled-sqlcipher-vendored-openssl', 'aarch64-pc-windows-msvc': 'bundled-sqlcipher-vendored-openssl' };

for (const [target, feature] of Object.entries(targets)) {
  const tree = execFileSync('cargo', ['tree', '--manifest-path', 'src-tauri/Cargo.toml', '--locked', ...offline, '--target', target, '-e', 'normal', '--prefix', 'none', '--no-dedupe', '--format', '{p}|{f}'], { cwd: new URL('../', import.meta.url), encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  const sqlite = [...new Set(tree.split('\n').filter((line) => /^(libsqlite3-sys|sqlite3-src|libsqlite3-src) /.test(line)))];
  assert.equal(sqlite.length, 1, `${target}: expected exactly one SQLite build, found ${JSON.stringify(sqlite)}`);
  const features = sqlite[0].split('|')[1].split(',');
  assert.ok(features.includes('bundled-sqlcipher'), `${target}: SQLite is not SQLCipher (${sqlite[0]})`);
  assert.ok(features.includes(feature), `${target}: expected ${feature} (${sqlite[0]})`);
  console.log(`${target}: ${sqlite[0].split('|')[0]} with ${feature}`);
}
console.log('Storage dependency check: one SQLCipher build per shipped target, no plain SQLite.');
