import { readdir, readFile, lstat } from 'node:fs/promises';
import path from 'node:path';

async function walk(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = [];
  for (const entry of entries) {
    const name = path.join(directory, entry.name);
    if (entry.isSymbolicLink()) throw new Error('The static build must not contain symlinks.');
    if (entry.isDirectory()) files.push(...await walk(name)); else files.push(name);
  }
  return files;
}

export async function checkSite(directory) {
  const root = path.resolve(directory);
  const errors = [];
  const required = ['index.html', 'contribute/index.html', 'roadmap/index.html', 'privacy/index.html', 'security/index.html', '404.html', 'robots.txt', 'sitemap-index.xml', 'og.png', 'favicon.svg', '_headers'];
  for (const name of required) {
    try { await lstat(path.join(root, name)); } catch { errors.push(`Missing static output: ${name}`); }
  }
  if (errors.length) return { ok: false, errors, pages: [] };
  const files = await walk(root);
  const pages = files.filter((file) => file.endsWith('.html'));
  const titles = new Set();
  for (const file of pages) {
    const relative = path.relative(root, file).replaceAll(path.sep, '/');
    const html = await readFile(file, 'utf8');
    const title = /<title[^>]*>([\s\S]*?)<\/title>/i.exec(html)?.[1]?.trim();
    if (!title || titles.has(title)) errors.push(`${relative}: missing or duplicate title.`); else titles.add(title);
    if ((html.match(/<h1(?:\s|>)/gi) ?? []).length !== 1) errors.push(`${relative}: use exactly one H1.`);
    if (!/<html[^>]*\blang="en"/i.test(html)) errors.push(`${relative}: document language missing.`);
    if (!/<meta[^>]*name="description"[^>]*content="[^"]+"/i.test(html)) errors.push(`${relative}: description missing.`);
    if (!/<link[^>]*rel="canonical"[^>]*href="https:\/\/atriveo\.com(?:\/[^"?#]*)?"/i.test(html)) errors.push(`${relative}: canonical must use the production domain without query/hash.`);
    if (/<script[^>]+src="https?:\/\/[^" ]*(?:googletagmanager|google-analytics)/i.test(html)) errors.push(`${relative}: analytics must not be loaded unconditionally.`);
    if (/<img\b(?![^>]*\balt=)[^>]*>/i.test(html)) errors.push(`${relative}: image alt text missing.`);
    for (const match of html.matchAll(/\b(?:href|src)="([^"#]+)(?:#[^"]*)?"/g)) {
      const href = match[1].replaceAll('&amp;', '&');
      if (/^(?:https?:|mailto:|tel:|data:)/.test(href)) continue;
      if (/^[a-z][a-z0-9+.-]*:/i.test(href)) { errors.push(`${relative}: unsupported link scheme.`); continue; }
      const clean = href.split('?')[0];
      if (!clean) continue;
      const candidate = clean.startsWith('/') ? path.join(root, clean) : path.resolve(path.dirname(file), clean);
      if (candidate !== root && !candidate.startsWith(root + path.sep)) { errors.push(`${relative}: path escapes build output.`); continue; }
      const target = clean.endsWith('/') ? path.join(candidate, 'index.html') : candidate;
      try { await lstat(target); } catch { errors.push(`${relative}: broken local link ${clean}`); }
    }
  }
  return { ok: errors.length === 0, errors, pages: pages.map((file) => path.relative(root, file)) };
}
