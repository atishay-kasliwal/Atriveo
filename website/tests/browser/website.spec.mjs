import { test, expect } from './fixture.mjs';

test('first visit makes no analytics request; declining keeps all site features usable', async ({ page, siteRequests }) => {
  await page.goto('/?synthetic_private_marker=1');
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Everything you copy');
  await expect(page.getByRole('complementary', { name: 'Optional website analytics' })).toBeVisible();
  expect(siteRequests.analytics).toEqual([]);
  await page.getByRole('button', { name: 'No thanks', exact: true }).click();
  await page.getByRole('button', { name: 'Dark', exact: true }).click();
  await expect(page.locator('[data-study]')).toHaveAttribute('data-mode', 'dark');
  expect(siteRequests.analytics).toEqual([]);
  expect(siteRequests.external).toEqual([]);
  await expect(page.getByRole('link', { name: 'Explore on GitHub' })).toHaveAttribute('href', 'https://github.com/atishay-kasliwal/Atriveo');
});

test('consent loads one mocked tag and only sanitized allowlisted event parameters', async ({ page, siteRequests }) => {
  await page.goto('/?synthetic_private_marker=1#private');
  await page.getByRole('button', { name: 'Allow analytics', exact: true }).click();
  await expect(page.locator('#atriveo-analytics-tag')).toHaveCount(1);
  await page.getByRole('button', { name: 'Dark', exact: true }).click();
  const queue = await page.evaluate(() => window.dataLayer.map((item) => Array.from(item)));
  expect(JSON.stringify(queue)).not.toContain('synthetic_private_marker');
  expect(JSON.stringify(queue)).not.toContain('#private');
  expect(queue.find((item) => item[1] === 'design_preview_change')[2].appearance).toBe('dark');
  expect(siteRequests.analytics).toHaveLength(1);
  expect(siteRequests.external).toEqual([]);
});

test('withdrawal removes the tag, reloads with analytics off and does not send denied pings', async ({ page, siteRequests }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Allow analytics', exact: true }).click();
  await page.getByRole('button', { name: 'Analytics settings', exact: true }).click();
  await page.getByRole('button', { name: 'Keep analytics off', exact: true }).click();
  await expect(page.locator('#atriveo-analytics-tag')).toHaveCount(0);
  await page.getByRole('button', { name: 'Dark', exact: true }).click();
  expect(siteRequests.analytics).toHaveLength(1);
  expect(siteRequests.external).toEqual([]);
});

test('mobile navigation, compact headings and reduced motion retain all content', async ({ page, siteRequests }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto('/');
  await page.getByRole('button', { name: 'No thanks', exact: true }).click();
  await page.getByText('Menu', { exact: true }).click();
  await page.getByRole('navigation', { name: 'Mobile navigation' }).getByRole('link', { name: 'Contribute', exact: true }).click();
  await expect(page.getByRole('heading', { level: 1 })).toContainText('Start with an issue');
  expect(await page.locator('html').evaluate((element) => element.scrollWidth <= window.innerWidth)).toBe(true);
  expect(await page.getByRole('heading', { level: 1 }).evaluate((element) => parseFloat(getComputedStyle(element).fontSize))).toBeLessThanOrEqual(44);
  expect(siteRequests.external).toEqual([]);
});

test('skip link and native consent dialog are keyboard accessible', async ({ page, siteRequests }) => {
  await page.goto('/');
  await page.keyboard.press('Tab');
  await expect(page.getByRole('link', { name: 'Skip to content' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(page.locator('#main')).toBeFocused();
  await page.getByRole('button', { name: 'Analytics settings', exact: true }).focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('dialog', { name: 'Analytics settings' })).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.getByRole('button', { name: 'Analytics settings', exact: true })).toBeFocused();
  expect(siteRequests.analytics).toEqual([]);
});

test('404 is a real error response and no-JavaScript pages remain readable', async ({ page, browser, siteRequests }) => {
  const response = await page.goto('/not-a-real-page/');
  expect(response.status()).toBe(404);
  await expect(page.getByRole('heading', { level: 1 })).toContainText('This one got away');
  const context = await browser.newContext({ javaScriptEnabled: false });
  const staticPage = await context.newPage();
  const { serveBuild } = await import('./fixture.mjs');
  await serveBuild(staticPage);
  await staticPage.goto('https://atriveo.com/');
  await expect(staticPage.getByRole('heading', { level: 1 })).toBeVisible();
  await expect(staticPage.getByRole('link', { name: 'Explore on GitHub' })).toBeVisible();
  await context.close();
  expect(siteRequests.analytics).toEqual([]);
});


test('phone workspace study exposes its dock and all categories through keyboard scrolling', async ({ page, siteRequests }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto('/');
  await page.getByRole('button', { name: 'No thanks', exact: true }).click();
  const preview = page.getByRole('region', { name: 'Horizontal workspace design preview' });
  await preview.focus();
  await expect(preview).toBeFocused();
  const layout = await preview.evaluate((element) => ({ width: element.clientWidth, content: element.scrollWidth, height: element.clientHeight, imageHeight: element.querySelector('img').getBoundingClientRect().height }));
  expect(siteRequests.external).toEqual([]);
  expect(siteRequests.analytics).toEqual([]);
  expect(layout.content).toBeGreaterThan(layout.width);
  expect(Math.abs(layout.height - layout.imageHeight)).toBeLessThanOrEqual(2);
  await page.keyboard.press('ArrowRight');
  await expect.poll(() => preview.evaluate((element) => element.scrollLeft)).toBeGreaterThan(0);
  await page.getByRole('button', { name: 'Dark', exact: true }).click();
  await expect(page.getByRole('link', { name: 'Open full study' })).toHaveAttribute('href', '/images/smoked-study.svg');
  expect(await page.locator('html').evaluate((element) => element.scrollWidth <= innerWidth)).toBe(true);
});


test('category explorer changes examples with pointer and keyboard, without analytics', async ({ page, siteRequests }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'No thanks', exact: true }).click();
  const textTab = page.getByRole('tab', { name: 'Text', exact: true });
  await textTab.focus();
  await page.keyboard.press('ArrowRight');
  const code = page.getByRole('tab', { name: 'Code', exact: true });
  await expect(code).toBeFocused();
  await expect(code).toHaveAttribute('aria-selected', 'true');
  await expect(page.getByRole('tabpanel', { name: 'Code', exact: true })).toContainText('A little less rewriting');
  await page.keyboard.press('End');
  await expect(page.getByRole('tab', { name: 'Snippets', exact: true })).toBeFocused();
  await page.getByRole('tab', { name: 'Colors', exact: true }).click();
  await expect(page.getByRole('tabpanel', { name: 'Colors', exact: true })).toContainText('#A8B8CE');
  await expect(page.getByRole('tabpanel')).toHaveCount(1);
  expect(siteRequests.analytics).toEqual([]);
  expect(siteRequests.external).toEqual([]);
});
