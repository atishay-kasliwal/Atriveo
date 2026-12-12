import { expect, test } from '@playwright/test';

test('starts empty with a persistent dock and no clipboard or storage access', async ({ page }) => {
  await page.addInitScript(() => {
    const forbidden = () => { throw new Error('Foundation must not access the clipboard.'); };
    Object.defineProperty(navigator, 'clipboard', { value: { read: forbidden, readText: forbidden, write: forbidden, writeText: forbidden } });
  });
  const errors: string[] = [];
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto('/');
  await expect(page.getByRole('main', { name: 'Atriveo workspace' })).toBeVisible();
  await expect(page.getByText('Clipboard access off', { exact: true })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Password vault unavailable; future release' })).toBeDisabled();
  await expect(page.getByRole('region', { name: /^(Text|Code|Links|Images) category$/ })).toHaveCount(4);
  await expect(page.getByRole('button', { name: 'Restore Colors category' })).toBeVisible();
  await page.getByRole('button', { name: 'Try sample content' }).click();
  await page.getByRole('button', { name: 'Preview history.ts' }).click();
  await expect(page.getByRole('dialog')).toContainText('Read-only sample.');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Clear samples' }).click();
  expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
  expect(errors).toEqual([]);
});

test('restores and minimizes columns in one horizontal row at narrow widths', async ({ page }) => {
  await page.setViewportSize({ width: 800, height: 620 });
  await page.goto('/');
  await page.getByRole('button', { name: 'Restore Colors category' }).click();
  const columns = page.getByRole('region', { name: /^(Text|Code|Links|Images|Colors) category$/ });
  await expect(columns).toHaveCount(5);
  const tops = await columns.evaluateAll((nodes) => nodes.map((node) => Math.round(node.getBoundingClientRect().top)));
  expect(new Set(tops).size).toBe(1);
  await page.getByRole('button', { name: 'Minimize Colors category' }).click();
  await expect(page.getByRole('button', { name: 'Restore Colors category' })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Minimized categories' })).toBeInViewport();
});

test('global sample search finds hidden categories without altering the layout', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Try sample content' }).click();
  await page.getByRole('searchbox', { name: 'Search workspace' }).fill('Deep slate');
  await expect(page.getByRole('button', { name: 'Preview Deep slate' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Restore Colors category' })).toBeVisible();
  await page.getByRole('searchbox').press('Escape');
  await expect(page.getByRole('region', { name: 'Colors category', exact: true })).toHaveCount(0);
  await expect(page.getByRole('region', { name: 'Text category', exact: true })).toBeVisible();
});

test('appearance follows system changes and allows explicit light/dark overrides', async ({ page }) => {
  await page.emulateMedia({ colorScheme: 'light' });
  await page.goto('/');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await page.emulateMedia({ colorScheme: 'dark' });
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await page.getByRole('radio', { name: 'Light', exact: true }).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'light');
  await page.getByRole('radio', { name: 'Dark', exact: true }).click();
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await page.keyboard.press('Escape');
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await expect(page.getByRole('button', { name: 'Workspace settings', exact: true })).toBeFocused();
});

test('search shortcut and read-only preview support keyboard navigation', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Try sample content' }).click();
  await page.keyboard.press('Control+k');
  await expect(page.getByRole('searchbox')).toBeFocused();
  await page.getByRole('searchbox').fill('history.ts');
  const result = page.getByRole('button', { name: 'Preview history.ts' });
  await result.focus();
  await page.keyboard.press('Enter');
  await expect(page.getByRole('dialog', { name: 'history.ts' })).toContainText('const items');
  await page.keyboard.press('Escape');
  await expect(result).toBeFocused();
});

test('sample actions remain usable offline without external requests', async ({ page, context }) => {
  const externalRequests: string[] = [];
  page.on('request', (request) => {
    if (!request.url().startsWith('http://127.0.0.1:4173/')) externalRequests.push(request.url());
  });
  await page.goto('/');
  await context.setOffline(true);
  await page.getByRole('button', { name: 'Try sample content' }).click();
  await page.getByRole('searchbox').fill('Workspace review');
  await page.getByRole('button', { name: 'Preview Workspace review' }).click();
  await expect(page.getByRole('dialog')).toContainText('https://example.org/review');
  await expect(page.getByRole('dialog').getByRole('link')).toHaveCount(0);
  expect(externalRequests).toEqual([]);
});

test('an invalid native status never enables or claims privileged features', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, '__TAURI_INTERNALS__', { value: { invoke: async () => ({ protocolVersion: 1, mode: 'foundation', clipboardAccess: true, persistentPayloads: false, externalProcessing: false, appVersion: '0.1.0', platform: 'test' }) } });
    Object.defineProperty(window, 'isTauri', { value: true });
  });
  await page.goto('/');
  await expect(page.getByText('Status unavailable', { exact: true })).toBeVisible();
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await expect(page.getByRole('dialog')).toContainText('No additional access has been enabled.');
});

type MockSettings = { appearance: string; expandedCategories: string[]; keepRunningInBackground: boolean };

async function mockDesktop(page: import('@playwright/test').Page, storage: string, settings: MockSettings) {
  await page.addInitScript(({ storage, settings }) => {
    const saved: unknown[] = [];
    (window as unknown as { __savedSettings: unknown[] }).__savedSettings = saved;
    const status = { protocolVersion: 1, mode: 'foundation', clipboardAccess: false, persistentPayloads: false, externalProcessing: false, appVersion: '0.1.0', platform: 'macos' };
    Object.defineProperty(window, '__TAURI_INTERNALS__', { value: { invoke: async (command: string, args: { request: { settings?: unknown } }) => {
      if (command === 'foundation_status') return status;
      if (command === 'read_settings') return { protocolVersion: 1, settings, storage };
      if (command === 'save_settings') { saved.push(args.request.settings); return { protocolVersion: 1, settings: args.request.settings, storage: storage === 'firstRun' ? 'saved' : storage }; }
      throw new Error(`Unexpected command ${command}`);
    } } });
    Object.defineProperty(window, 'isTauri', { value: true });
  }, { storage, settings });
}

test('restores saved layout and appearance, and saves changes through the core', async ({ page }) => {
  await mockDesktop(page, 'saved', { appearance: 'dark', expandedCategories: ['colors', 'text'], keepRunningInBackground: true });
  await page.goto('/');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.getByRole('region', { name: /^(Text|Code|Links|Images|Colors) category$/ })).toHaveCount(2);
  await page.getByRole('button', { name: 'Minimize Colors category' }).click();
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await page.getByRole('switch', { name: 'Keep Atriveo running in the background' }).uncheck();
  await expect.poll(() => page.evaluate(() => (window as unknown as { __savedSettings: unknown[] }).__savedSettings.at(-1))).toEqual({ appearance: 'dark', expandedCategories: ['text'], keepRunningInBackground: false });
  await expect(page.getByRole('dialog')).toContainText('saved on this device');
  expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
});

test('a first run starts with defaults and does not save until something changes', async ({ page }) => {
  await mockDesktop(page, 'firstRun', { appearance: 'system', expandedCategories: ['text', 'code', 'links', 'images'], keepRunningInBackground: true });
  await page.goto('/');
  await expect(page.getByRole('region', { name: /^(Text|Code|Links|Images) category$/ })).toHaveCount(4);
  await page.waitForTimeout(200);
  expect(await page.evaluate(() => (window as unknown as { __savedSettings: unknown[] }).__savedSettings.length)).toBe(0);
});

for (const [storage, message] of [
  ['recovered', 'The unreadable file was kept aside, not deleted.'],
  ['unavailable', 'Changes last until Atriveo quits.'],
] as const) {
  test(`explains ${storage} preferences without losing the workspace`, async ({ page }) => {
    await mockDesktop(page, storage, { appearance: 'system', expandedCategories: ['text', 'code', 'links', 'images'], keepRunningInBackground: true });
    await page.goto('/');
    await expect(page.getByRole('status')).not.toHaveText('');
    await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
    await expect(page.getByRole('dialog')).toContainText(message);
    await expect(page.getByRole('region', { name: 'Text category', exact: true })).toBeVisible();
  });
}

test('the browser preview has no background setting and says preferences reset', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await expect(page.getByRole('dialog')).toContainText('reset when this preview reloads');
  await expect(page.getByRole('switch')).toHaveCount(0);
});

async function mockHistory(page: import('@playwright/test').Page, initial: Record<string, unknown>) {
  await page.addInitScript((initial) => {
    const calls: unknown[] = [];
    let current = { protocolVersion: 1, encrypted: true, ...initial };
    (window as unknown as { __historyCalls: unknown[] }).__historyCalls = calls;
    const status = { protocolVersion: 1, mode: 'foundation', clipboardAccess: false, persistentPayloads: false, externalProcessing: false, appVersion: '0.1.0', platform: 'macos' };
    const settings = { appearance: 'system', expandedCategories: ['text', 'code', 'links', 'images'], keepRunningInBackground: true };
    Object.defineProperty(window, '__TAURI_INTERNALS__', { value: { invoke: async (command: string, args: { request: Record<string, unknown> }) => {
      if (command === 'foundation_status') return status;
      if (command === 'read_settings') return { protocolVersion: 1, settings, storage: 'saved' };
      if (command === 'history_status') return current;
      if (command === 'delete_all_history') { calls.push([command, args.request]); current = { ...current, itemCount: 0 }; return current; }
      if (command === 'set_aside_history') { calls.push([command, args.request]); current = { ...current, health: 'created', itemCount: 0 }; return current; }
      throw new Error(`Unexpected command ${command}`);
    } } });
    Object.defineProperty(window, 'isTauri', { value: true });
  }, initial);
}

test('shows encrypted history and deletes it only after confirmation', async ({ page }) => {
  await mockHistory(page, { health: 'ready', itemCount: 3 });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'History storage' });
  await expect(section).toContainText('Encrypted on this device · 3 items');
  await section.getByRole('button', { name: 'Delete all history' }).click();
  await expect(section).toContainText('permanently deleted');
  await section.getByRole('button', { name: 'Cancel' }).click();
  expect(await page.evaluate(() => (window as unknown as { __historyCalls: unknown[] }).__historyCalls.length)).toBe(0);
  await section.getByRole('button', { name: 'Delete all history' }).click();
  await section.getByRole('button', { name: 'Delete everything' }).click();
  await expect(section).toContainText('0 items');
  expect(await page.evaluate(() => (window as unknown as { __historyCalls: unknown[] }).__historyCalls)).toEqual([['delete_all_history', { protocolVersion: 1, confirmation: 'delete-all-history' }]]);
});

test('unreadable history offers set aside, never deletion', async ({ page }) => {
  await mockHistory(page, { health: 'keysMissing', itemCount: null });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'History storage' });
  await expect(section).toContainText('key is missing. It has not been changed.');
  await expect(section.getByRole('button', { name: 'Delete all history' })).toHaveCount(0);
  await section.getByRole('button', { name: 'Set aside and start fresh' }).click();
  await expect(section).toContainText('Nothing is deleted.');
  await section.getByRole('button', { name: 'Set aside' }).click();
  await expect(section).toContainText('Encrypted on this device · 0 items');
});

test('an unverifiable history status is shown as unavailable', async ({ page }) => {
  await mockHistory(page, { health: 'something-else', itemCount: 1 });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await expect(page.getByRole('region', { name: 'History storage' })).toContainText('unavailable on this device');
});
