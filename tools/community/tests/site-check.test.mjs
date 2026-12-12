import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, mkdir, writeFile, rm } from 'node:fs/promises';
import os from 'node:os';
import path from 'node:path';
import { checkSite } from '../site-check.mjs';

test('a missing build is reported as a failure, never a pass', async () => {
  const directory = await mkdtemp(path.join(os.tmpdir(), 'atriveo-site-check-'));
  try {
    const result = await checkSite(directory);
    assert.equal(result.ok, false);
    assert.ok(result.errors.some((message) => message.includes('index.html')));
  } finally { await rm(directory, { recursive: true, force: true }); }
});

test('the built site validator rejects unconditional analytics and broken local links', async () => {
  const directory = await mkdtemp(path.join(os.tmpdir(), 'atriveo-site-fixture-'));
  try {
    const names = ['index.html', 'contribute/index.html', 'roadmap/index.html', 'privacy/index.html', 'security/index.html', '404.html'];
    for (const [index, name] of names.entries()) {
      await mkdir(path.dirname(path.join(directory, name)), { recursive: true });
      await writeFile(path.join(directory, name), `<html lang="en"><head><title>Page ${index}</title><meta name="description" content="A synthetic page."><link rel="canonical" href="https://atriveo.com/"></head><body><h1>Example</h1>${index === 0 ? '<script src="https://www.googletagmanager.com/gtag/js?id=G-TEST123456"></script><a href="/missing/">Broken</a>' : ''}</body></html>`);
    }
    for (const name of ['robots.txt', 'sitemap-index.xml', 'og.png', 'favicon.svg', '_headers']) await writeFile(path.join(directory, name), 'synthetic fixture');
    const result = await checkSite(directory);
    assert.equal(result.ok, false);
    assert.ok(result.errors.some((message) => message.includes('analytics')));
    assert.ok(result.errors.some((message) => message.includes('broken local link')));
  } finally { await rm(directory, { recursive: true, force: true }); }
});
