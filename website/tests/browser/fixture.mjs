import { test as base, expect } from '@playwright/test';
import { readFile, stat } from 'node:fs/promises';
import path from 'node:path';

export async function serveBuild(page) {
  const root = path.resolve('dist');
  const headersFile = await readFile(path.join(root, '_headers'), 'utf8');
  const csp = /^\s+Content-Security-Policy: (.+)$/m.exec(headersFile)?.[1];
  const requests = { analytics: [], external: [] };
  await page.route('**/*', async (route) => {
    const url = new URL(route.request().url());
    if (url.hostname === 'www.googletagmanager.com') {
      requests.analytics.push(url.href);
      // A local stub only: no real tag or event is sent into the owner's GA stream.
      await route.fulfill({ status: 200, contentType: 'application/javascript', body: 'window.__analyticsStubLoaded = true;' });
      return;
    }
    if (url.origin !== 'https://atriveo.com') { requests.external.push(url.href); await route.abort(); return; }
    let filename = path.resolve(root, `.${decodeURIComponent(url.pathname)}`);
    if (filename !== root && !filename.startsWith(root + path.sep)) { await route.fulfill({ status: 400, body: 'Invalid path' }); return; }
    let status = 200;
    try { if ((await stat(filename)).isDirectory()) filename = path.join(filename, 'index.html'); }
    catch { filename = path.join(root, '404.html'); status = 404; }
    const mime = { '.html': 'text/html', '.css': 'text/css', '.js': 'application/javascript', '.mjs': 'application/javascript', '.svg': 'image/svg+xml', '.png': 'image/png', '.webp': 'image/webp', '.woff2': 'font/woff2', '.xml': 'application/xml', '.txt': 'text/plain' }[path.extname(filename)] ?? 'application/octet-stream';
    await route.fulfill({ status, contentType: mime, headers: { 'Content-Security-Policy': csp ?? '', 'Referrer-Policy': 'no-referrer', 'X-Content-Type-Options': 'nosniff' }, body: await readFile(filename) });
  });
  return requests;
}

export const test = base.extend({
  siteRequests: [async ({ page }, use) => { const requests = await serveBuild(page); await use(requests); }, { auto: true }],
});
export { expect };
