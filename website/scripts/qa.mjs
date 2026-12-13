import { chromium } from '@playwright/test';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { createRequire } from 'node:module';
import path from 'node:path';
import { serveBuild } from '../tests/browser/fixture.mjs';

const require = createRequire(import.meta.url);
const axeSource = await readFile(require.resolve('axe-core/axe.min.js'), 'utf8');
const root = path.resolve('.shots');
await mkdir(root, { recursive: true });
const browser = await chromium.launch();
const summary = { note: 'Production static build rendered through a local route fixture. No live Google tag, production hosting or external analytics event is exercised. Timing is lab evidence, not deployed-network performance.', pages: [] };
const routes = [['home', '/'], ['contribute', '/contribute/'], ['roadmap', '/roadmap/'], ['privacy', '/privacy/'], ['security', '/security/'], ['404', '/missing-page/']];
for (const [name, route] of routes) {
  const directory = path.join(root, name); await mkdir(directory, { recursive: true });
  const report = { path: route, modes: {} };
  for (const [mode, viewport, reducedMotion] of [['desktop', { width: 1440, height: 1000 }, 'no-preference'], ['mobile', { width: 390, height: 844 }, 'no-preference'], ['reduced', { width: 1440, height: 1000 }, 'reduce']]) {
    const context = await browser.newContext({ viewport, reducedMotion });
    const page = await context.newPage(); const requests = await serveBuild(page); const errors = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.goto(`https://atriveo.com${route}`);
    await page.evaluate(async () => {
      await document.fonts.ready;
      const images = [...document.images];
      images.forEach((image) => { image.loading = 'eager'; });
      await Promise.all(images.map((image) => image.decode().catch(() => {})));
    });
    const decline = page.getByRole('button', { name: 'No thanks', exact: true });
    if (await decline.isVisible()) { if (name === 'home') await page.screenshot({ path: path.join(directory, `${mode}-consent.png`) }); await decline.click(); }
    await page.screenshot({ path: path.join(directory, `${mode}.png`), fullPage: true });
    await page.evaluate(axeSource);
    const a11y = await page.evaluate(async () => window.axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa'] } }));
    const layout = await page.evaluate(() => ({ overflowX: document.documentElement.scrollWidth > innerWidth, h1Count: document.querySelectorAll('h1').length, h1Size: getComputedStyle(document.querySelector('h1')).fontSize }));
    report.modes[mode] = { ...layout, errors, analyticsRequests: requests.analytics.length, externalRequests: requests.external, a11y: a11y.violations.map(({ id, impact, description, nodes }) => ({ id, impact, description, targets: nodes.map((node) => node.target) })) };
    if (name === 'home' && mode === 'mobile') {
      const preview = page.getByRole('region', { name: 'Horizontal workspace design preview' });
      await preview.focus();
      await preview.evaluate((element) => { element.scrollLeft = element.scrollWidth; });
      await page.screenshot({ path: path.join(directory, 'mobile-study-end.png') });
      await preview.evaluate((element) => { element.scrollLeft = 0; });
    }
    if (name === 'home' && mode === 'desktop') {
      await page.getByRole('tab', { name: 'Code', exact: true }).click();
      await page.waitForTimeout(220);
      await page.screenshot({ path: path.join(directory, 'category-code.png'), fullPage: true });
      await page.getByRole('tab', { name: 'Colors', exact: true }).click();
      await page.waitForTimeout(220);
      await page.screenshot({ path: path.join(directory, 'category-colors.png'), fullPage: true });
      const target = page.getByRole('link', { name: 'Explore on GitHub', exact: true });
      await target.screenshot({ path: path.join(directory, 'hover-rest.png') }); await target.hover(); await page.waitForTimeout(200); await target.screenshot({ path: path.join(directory, 'hover-active.png') });
      await target.focus(); await page.keyboard.press('Shift+Tab'); await page.keyboard.press('Tab');
      if (!await target.evaluate((element) => element.matches(':focus-visible'))) throw new Error('Primary CTA keyboard focus must be visible.');
      await page.screenshot({ path: path.join(directory, 'keyboard-focus.png') });
      await page.getByRole('button', { name: 'Dark', exact: true }).click(); await page.waitForTimeout(250); await page.screenshot({ path: path.join(directory, 'dark-study.png') });
    }
    if (name === 'home' && mode === 'desktop') {
      await page.getByRole('button', { name: 'Analytics settings', exact: true }).click();
      await page.screenshot({ path: path.join(directory, 'analytics-dialog.png') });
    }
    await context.close();
  }
  await writeFile(path.join(directory, 'report.json'), JSON.stringify(report, null, 2)); summary.pages.push({ name, ...report });
}
await browser.close();
await writeFile(path.join(root, 'summary.json'), JSON.stringify(summary, null, 2));
const failures = summary.pages.flatMap((page) => Object.entries(page.modes).flatMap(([mode, result]) => [...result.errors.map((error) => `${page.name}/${mode}: ${error}`), ...(result.overflowX ? [`${page.name}/${mode}: horizontal overflow`] : []), ...result.a11y.map((rule) => `${page.name}/${mode}: ${rule.id} (${rule.impact})`)]));
console.log(JSON.stringify({ pages: summary.pages.length, modes: 3, failures }, null, 2));
if (failures.length) process.exitCode = 1;
