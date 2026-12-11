// Checks every resolved Cargo and npm package against the license allowlist
// and writes a machine-readable inventory. Usage:
//   node scripts/check-licenses.mjs [--offline] [--out path/to/inventory.json]
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { readFile, writeFile } from 'node:fs/promises';

const root = new URL('../', import.meta.url);
const args = process.argv.slice(2);
const outIndex = args.indexOf('--out');
const out = outIndex >= 0 ? args[outIndex + 1] : null;

// Permissive licenses compatible with distributing Apache-2.0 Atriveo binaries.
// MPL-2.0 is file-level copyleft: allowed unmodified, with notices and a source link.
// `blessing` is SQLite's public-domain dedication; `WTFPL` is one of libtomcrypt's
// licenses, bundled (not compiled on macOS/Windows) by sqlcipher-src. Both added by ADR 0004.
const ALLOWED = new Set([
  '0BSD', 'Apache-2.0', 'Apache-2.0 WITH LLVM-exception', 'BSD-2-Clause', 'BSD-3-Clause', 'CC0-1.0',
  'ISC', 'MIT', 'MIT-0', 'MPL-2.0', 'Unicode-3.0', 'Unlicense', 'Zlib', 'blessing', 'WTFPL',
]);
const NOTICE_REQUIRED = new Set(['MPL-2.0']);

/** Evaluate an SPDX expression: OR needs one allowed side, AND needs both. */
export function evaluate(expression) {
  const tokens = expression.replace(/\//g, ' OR ').replace(/([()])/g, ' $1 ').trim().split(/\s+/);
  let index = 0;
  const peek = () => tokens[index];
  const term = () => {
    if (peek() === '(') { index += 1; const value = or(); assert.equal(tokens[index++], ')', `Unbalanced: ${expression}`); return value; }
    let id = tokens[index++];
    assert.ok(id && !['AND', 'OR', ')'].includes(id), `Malformed license: ${expression}`);
    if (peek() === 'WITH') { index += 1; id = `${id} WITH ${tokens[index++]}`; }
    return ALLOWED.has(id);
  };
  const and = () => { let value = term(); while (peek() === 'AND') { index += 1; value = term() && value; } return value; };
  const or = () => { let value = and(); while (peek() === 'OR') { index += 1; value = and() || value; } return value; };
  const result = or();
  assert.equal(index, tokens.length, `Malformed license: ${expression}`);
  return result;
}

const cargoArgs = ['metadata', '--format-version', '1', '--locked', '--manifest-path', 'src-tauri/Cargo.toml'];
if (args.includes('--offline')) cargoArgs.push('--offline');
const metadata = JSON.parse(execFileSync('cargo', cargoArgs, { cwd: root, maxBuffer: 64 * 1024 * 1024 }));
const lock = JSON.parse(await readFile(new URL('package-lock.json', root), 'utf8'));

const inventory = [
  ...metadata.packages.map((pkg) => ({
    ecosystem: 'cargo', name: pkg.name, version: pkg.version, license: pkg.license ?? null,
    scope: pkg.source ? 'dependency' : 'atriveo', repository: pkg.repository ?? null,
  })),
  ...Object.entries(lock.packages).filter(([path]) => path).map(([path, pkg]) => ({
    ecosystem: 'npm', name: path.replace(/^.*node_modules\//, ''), version: pkg.version, license: pkg.license ?? null,
    scope: pkg.dev ? 'development' : 'dependency', repository: null,
  })),
].sort((a, b) => `${a.ecosystem}/${a.name}@${a.version}`.localeCompare(`${b.ecosystem}/${b.name}@${b.version}`));

const failures = inventory.filter((pkg) => !pkg.license || !evaluate(pkg.license));
const notices = inventory.filter((pkg) => pkg.scope === 'dependency' && pkg.license && [...NOTICE_REQUIRED].some((id) => pkg.license.includes(id)) && !evaluate(pkg.license.replace(/MPL-2\.0/g, 'NOASSERTION')));

if (out) await writeFile(out, `${JSON.stringify({ generated: new Date().toISOString(), packages: inventory }, null, 2)}\n`);

const count = (ecosystem) => inventory.filter((pkg) => pkg.ecosystem === ecosystem).length;
console.log(`License check: ${count('cargo')} Cargo and ${count('npm')} npm packages.`);
if (notices.length) console.log(`MPL-2.0 only (ship notice and source link): ${notices.map((pkg) => `${pkg.name}@${pkg.version}`).join(', ')}`);
if (failures.length) {
  for (const pkg of failures) console.error(`Not allowed: ${pkg.ecosystem} ${pkg.name}@${pkg.version} (${pkg.license ?? 'no license declared'})`);
  process.exit(1);
}
console.log('All licenses are on the allowlist.');
