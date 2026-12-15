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

type MockSettings = { appearance: string; expandedCategories: string[]; keepRunningInBackground: boolean; captureEnabled?: boolean };

async function mockDesktop(page: import('@playwright/test').Page, storage: string, settings: MockSettings) {
  await page.addInitScript(({ storage, settings }) => {
    const saved: unknown[] = [];
    (window as unknown as { __savedSettings: unknown[] }).__savedSettings = saved;
    const status = { protocolVersion: 1, mode: 'foundation', clipboardAccess: false, persistentPayloads: false, externalProcessing: false, appVersion: '0.1.0', platform: 'macos' };
    Object.defineProperty(window, '__TAURI_INTERNALS__', { value: { invoke: async (command: string, args: { request: { settings?: unknown } }) => {
      if (command === 'foundation_status') return status;
      if (command === 'read_settings') return { protocolVersion: 1, settings: { captureEnabled: false, ...settings }, storage };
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
  await expect.poll(() => page.evaluate(() => (window as unknown as { __savedSettings: unknown[] }).__savedSettings.at(-1))).toEqual({ appearance: 'dark', expandedCategories: ['text'], keepRunningInBackground: false, captureEnabled: false, columnWidths: {}, layoutPresets: [], summonShortcut: null });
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
    await expect(page.locator('.sr-only[role="status"]')).not.toHaveText('');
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
    const settings = { appearance: 'system', expandedCategories: ['text', 'code', 'links', 'images'], keepRunningInBackground: true, captureEnabled: false };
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

async function mockCapture(page: import('@playwright/test').Page, options: { captureEnabled: boolean; captureState?: string; previews?: boolean; extraItems?: { id: string; category: string; preview: string | null; formats: string[]; updatedAt: number; pinned: boolean }[] }) {
  await page.addInitScript((options) => {
    const calls: unknown[] = [];
    (window as unknown as { __calls: unknown[] }).__calls = calls;
    const id = (n: number) => n.toString(16).padStart(32, '0');
    let items = [
      { id: id(1), category: 'text', preview: 'Synthetic meeting note', formats: ['text/plain'], updatedAt: Date.now() - 60_000, pinned: false },
      { id: id(2), category: 'links', preview: 'https://example.org/review', formats: ['text/plain'], updatedAt: Date.now() - 120_000, pinned: false },
      { id: id(4), category: 'images', preview: null, formats: ['image/png'], updatedAt: Date.now() - 30_000, pinned: false },
      { id: id(5), category: 'files', preview: 'file:///Users/synthetic/Report.pdf', formats: ['text/uri-list'], updatedAt: Date.now() - 40_000, pinned: false },
    ];
    items = [...(options.extraItems ?? []), ...items];
    let revision = 1;
    let capture = { protocolVersion: 1, state: options.captureEnabled ? (options.captureState ?? 'on') : 'off', stored: 0, skipped: 0, historyRevision: revision, platform: 'macos', private: false, privateCount: 0 };
    let privateItems: { id: string; category: string; preview: string | null; formats: string[]; updatedAt: number }[] = [];
    let retention = { maxDays: 90, maxItems: 5000, maxBytes: 2147483648 };
    let collections: { id: string; name: string; members: string[] }[] = [];
    let summon: string | null = null;
    let login = false;
    let otherHistory = false;
    const paste = { target: { token: 3, app: '70:0', name: 'TextEdit' } as unknown, permitted: true, problem: null as string | null };
    Object.assign(window, { __paste: paste });
    const settings: Record<string, unknown> = { appearance: 'system', expandedCategories: ['text', 'code', 'links', 'images'], keepRunningInBackground: true, captureEnabled: options.captureEnabled };
    const status = { protocolVersion: 1, mode: 'foundation', clipboardAccess: false, persistentPayloads: false, externalProcessing: false, appVersion: '0.1.0', platform: 'macos' };
    (window as unknown as { __capture: () => void }).__capture = () => {
      items = [{ id: id(3), category: 'code', preview: 'const synthetic = 1;', formats: ['text/plain'], updatedAt: Date.now(), pinned: false }, ...items];
      revision += 1;
      capture = { ...capture, stored: capture.stored + 1, historyRevision: revision };
    };
    Object.defineProperty(window, '__TAURI_INTERNALS__', { value: { invoke: async (command: string, args: { request: Record<string, unknown> }) => {
      const request = args?.request ?? {};
      if (command === 'foundation_status') return status;
      if (command === 'read_settings') return { protocolVersion: 1, settings, storage: 'saved' };
      if (command === 'save_settings') return { protocolVersion: 1, settings: request.settings, storage: 'saved' };
      if (command === 'history_status') return { protocolVersion: 1, health: 'ready', encrypted: true, itemCount: items.length, otherHistory };
      if (command === 'capture_status') return capture;
      if (command === 'set_capture') {
        calls.push([command, request]);
        if (request.enabled === true) capture = { ...capture, state: 'on' };
        if (request.paused === true) capture = { ...capture, state: 'paused' };
        if (request.paused === false) capture = { ...capture, state: 'on' };
        if (request.private === true) { capture = { ...capture, private: true }; privateItems = [{ id: id(99), category: 'text', preview: 'Synthetic private note', formats: ['text/plain'], updatedAt: Date.now() }]; revision += 1; capture = { ...capture, historyRevision: revision, privateCount: 1 }; }
        if (request.private === false) { capture = { ...capture, private: false, privateCount: 0 }; privateItems = []; revision += 1; capture = { ...capture, historyRevision: revision }; }
        return capture;
      }
      if (command === 'collections') {
        if (request.create) collections.push({ id: id(500 + collections.length), name: request.create as string, members: [] });
        if (request.delete) collections = collections.filter((c) => c.id !== request.delete);
        return { protocolVersion: 1, collections: collections.map((c) => ({ id: c.id, name: c.name, count: c.members.length })), itemIn: request.item ? collections.filter((c) => c.members.includes(request.item as string)).map((c) => c.id) : [] };
      }
      if (command === 'set_in_collection') {
        calls.push([command, request.collection, request.ids, request.member]);
        const c = collections.find((x) => x.id === request.collection)!;
        const ids = request.ids as string[];
        c.members = request.member ? [...new Set([...c.members, ...ids])] : c.members.filter((m) => !ids.includes(m));
        revision += 1; capture = { ...capture, historyRevision: revision };
        return ids.length;
      }
      if (command === 'list_history' && request.collection) {
        const c = collections.find((x) => x.id === request.collection);
        return { protocolVersion: 1, items: items.filter((item) => c?.members.includes(item.id) && (!request.category || item.category === request.category)) };
      }
      if (command === 'list_history') {
        const query = typeof request.query === 'string' ? request.query.toLowerCase() : '';
        const found = items.filter((item) => (request.category ? item.category === request.category : true) && (query ? (item.preview ?? '').toLowerCase().includes(query) : true));
        return { protocolVersion: 1, items: found };
      }
      if (command === 'retention') {
        if (request.retention) { calls.push([command, request.retention]); retention = request.retention as typeof retention; }
        return { protocolVersion: 1, retention };
      }
      if (command === 'set_pinned') {
        calls.push([command, request.id, request.pinned]);
        items = items.map((item) => item.id === request.id ? { ...item, pinned: request.pinned as boolean } : item);
        revision += 1; capture = { ...capture, historyRevision: revision };
        return request.pinned;
      }
      if (command === 'update_item') {
        calls.push([command, request.id, request.category, request.permanent]);
        items = items.map((item) => item.id === request.id ? { ...item, category: (request.category as string) ?? item.category, permanent: (request.permanent as boolean) ?? (item as { permanent?: boolean }).permanent } : item);
        revision += 1; capture = { ...capture, historyRevision: revision };
        return true;
      }
      if (command === 'delete_items') {
        calls.push([command, request.ids]);
        const ids = request.ids as string[];
        (window as unknown as { __deleted: typeof items }).__deleted = items.filter((i) => ids.includes(i.id));
        items = items.filter((i) => !ids.includes(i.id));
        revision += 1; capture = { ...capture, historyRevision: revision };
        return ids.length;
      }
      if (command === 'undo_delete') {
        calls.push([command, request.ids]);
        const back = (window as unknown as { __deleted?: typeof items }).__deleted ?? [];
        items = [...back, ...items];
        revision += 1; capture = { ...capture, historyRevision: revision };
        return back.length;
      }
      if (command === 'pin_items') {
        calls.push([command, request.ids, request.pinned]);
        return (request.ids as string[]).length;
      }
      if (command === 'edit_item_text') {
        calls.push([command, request.id, request.revision, request.text]);
        const item = items.find((i) => i.id === request.id) as { revision?: number; preview: string | null } | undefined;
        if (!item || (item.revision ?? 0) !== request.revision) return { protocolVersion: 1, revision: null };
        item.preview = request.text as string; item.revision = (item.revision ?? 0) + 1;
        revision += 1; capture = { ...capture, historyRevision: revision };
        return { protocolVersion: 1, revision: item.revision };
      }
      if (command === 'item_files') return { protocolVersion: 1, files: [
        { name: 'Report.pdf', folder: '/Users/synthetic', availability: 'available' },
        { name: 'Old notes.txt', folder: '/Users/synthetic', availability: 'missing' },
        { name: 'Shared.key', folder: '/Volumes/Team', availability: 'notChecked' },
      ] };
      if (command === 'item_thumbnail') {
        calls.push([command, request.id]);
        return options.previews === false
          ? { protocolVersion: 1, pngBase64: null, reason: 'unavailableOnPlatform' }
          : { protocolVersion: 1, pngBase64: 'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==', reason: null };
      }
      if (command === 'summon_shortcut') {
        if (request.change) {
          calls.push([command, request.shortcut]);
          const text = request.shortcut as string | null;
          if (text === 'Super+KeyC') return { protocolVersion: 1, shortcut: summon, active: summon !== null, problem: 'reserved' };
          if (text === 'Shift+KeyJ') return { protocolVersion: 1, shortcut: summon, active: summon !== null, problem: 'needsModifier' };
          summon = text === null ? null : text.toLowerCase().replace('keyk', 'KeyK');
        }
        return { protocolVersion: 1, shortcut: summon, active: summon !== null, problem: null };
      }
      if (command === 'create_backup' || command === 'restore_backup') {
        calls.push([command, request]);
        const restoring = command === 'restore_backup';
        const answer = (problem: string | null, more = {}) => ({ protocolVersion: 1, problem, items: 0, unavailable: 0, limitsLifted: false, ...more });
        if (request.passphrase === 'synthetic cancelled') return answer('cancelled');
        if (request.passphrase === 'synthetic wrong one') return answer('wrongPassphrase');
        if (!restoring) return answer(null, { items: items.length, unavailable: 1 });
        items = [{ id: id(77), category: 'text', preview: 'Synthetic restored note', formats: ['text/plain'], updatedAt: Date.now(), pinned: false }];
        otherHistory = true;
        settings.appearance = 'dark';
        revision += 1; capture = { ...capture, historyRevision: revision };
        return answer(null, { items: 1, limitsLifted: true });
      }
      if (command === 'paste_target') {
        if (request.requestPermission) { calls.push([command, request]); paste.permitted = true; }
        return { protocolVersion: 1, target: paste.target, permitted: paste.permitted };
      }
      if (command === 'paste_item') {
        calls.push([command, request]);
        const problem = paste.problem;
        paste.problem = null;
        return { protocolVersion: 1, problem, copied: problem === null || problem === 'notInFront' };
      }
      if (command === 'other_history') {
        calls.push([command, request]);
        if (request.action === 'remove-other-history') otherHistory = false;
        else { items = [{ id: id(78), category: 'text', preview: 'Synthetic earlier note', formats: ['text/plain'], updatedAt: Date.now(), pinned: false }]; revision += 1; capture = { ...capture, historyRevision: revision }; }
        return { protocolVersion: 1, health: 'ready', encrypted: true, itemCount: items.length, otherHistory };
      }
      if (command === 'launch_at_login') {
        if (typeof request.enabled === 'boolean') { calls.push([command, request.enabled]); login = request.enabled; }
        return { protocolVersion: 1, enabled: login, available: true };
      }
      if (command === 'list_private') return { protocolVersion: 1, items: privateItems };
      if (command === 'read_private_text') return { protocolVersion: 1, text: privateItems.find((item) => item.id === request.id)?.preview ?? null, truncated: false };
      if (command === 'copy_private') { calls.push([command, request.id]); return true; }
      if (command === 'read_item_text') return { protocolVersion: 1, text: items.find((item) => item.id === request.id)?.preview ?? null, truncated: false };
      if (command === 'copy_item') { calls.push([command, request.id]); return true; }
      if (command === 'delete_item') { calls.push([command, request.id]); items = items.filter((item) => item.id !== request.id); revision += 1; capture = { ...capture, historyRevision: revision }; return true; }
      throw new Error(`Unexpected command ${command}`);
    } } });
    Object.defineProperty(window, 'isTauri', { value: true });
  }, options);
}

const calls = (page: import('@playwright/test').Page) => page.evaluate(() => (window as unknown as { __calls: unknown[] }).__calls);

test('capture stays off until the user turns it on', async ({ page }) => {
  await mockCapture(page, { captureEnabled: false });
  await page.goto('/');
  await expect(page.getByRole('status', { name: 'Capture status' })).toHaveText('Capture off');
  const intro = page.getByRole('region', { name: 'Start capturing' });
  await expect(intro).toContainText('encrypted, on this device only');
  await expect(page.getByRole('button', { name: 'Try sample content' })).toHaveCount(0);
  await intro.getByRole('button', { name: 'Turn on capture' }).click();
  await expect(page.getByRole('status', { name: 'Capture status' })).toHaveText('Capturing');
  await expect(intro).toHaveCount(0);
  expect(await calls(page)).toEqual([['set_capture', { protocolVersion: 1, enabled: true, paused: null, private: null }]]);
});

test('captured items appear in their categories and refresh when history changes', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await expect(page.getByRole('region', { name: 'Text category' })).toContainText('Synthetic meeting note');
  await expect(page.getByRole('region', { name: 'Links category' })).toContainText('example.org/review');
  await page.evaluate(() => (window as unknown as { __capture: () => void }).__capture());
  await expect(page.getByRole('region', { name: 'Code category' })).toContainText('const synthetic = 1;', { timeout: 4000 });
});

test('search, copy and delete use the encrypted history', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('searchbox').fill('meeting');
  const result = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  await expect(result).toBeVisible();
  await result.click();
  await expect(page.getByRole('dialog')).toContainText('Synthetic meeting note');
  await page.getByRole('dialog').getByRole('button', { name: 'Copy' }).click();
  await expect(page.locator('.sr-only[role="status"]')).toHaveText('Copied.');
  await page.getByRole('dialog').getByRole('button', { name: 'Delete' }).click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  expect(await calls(page)).toEqual([['copy_item', '0'.repeat(31) + '1'], ['delete_item', '0'.repeat(31) + '1']]);
});

test('pause and resume, and a clear message when permission is needed', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Pause', exact: true }).click();
  await expect(page.getByRole('status', { name: 'Capture status' })).toHaveText('Paused');
  await page.getByRole('button', { name: 'Resume', exact: true }).click();
  await expect(page.getByRole('status', { name: 'Capture status' })).toHaveText('Capturing');

  const denied = await page.context().newPage();
  await mockCapture(denied, { captureEnabled: true, captureState: 'permissionNeeded' });
  await denied.goto('/');
  await expect(denied.getByRole('region', { name: 'Clipboard permission' })).toContainText('Paste from Other Apps');
  await expect(denied.getByRole('status', { name: 'Capture status' })).toHaveText('Permission needed');
});

test('apps can be excluded from capture, from suggestions or by name', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.addInitScript(() => {
    let apps: string[] = [];
    const internals = (window as unknown as { __TAURI_INTERNALS__: { invoke: (c: string, a: { request: Record<string, unknown> }) => Promise<unknown> } }).__TAURI_INTERNALS__;
    const base = internals.invoke;
    internals.invoke = async (command, args) => {
      if (command === 'list_exclusions') return { protocolVersion: 1, apps, recentSources: ['com.example.Notes', 'com.example.Vault'] };
      if (command === 'set_exclusion') {
        const { app, excluded } = args.request as { app: string; excluded: boolean };
        if (!/^[\w .()+-]+$/.test(app)) throw new Error('invalid');
        apps = excluded ? [...new Set([...apps, app])] : apps.filter((a) => a !== app);
        return { protocolVersion: 1, apps, recentSources: ['com.example.Notes', 'com.example.Vault'] };
      }
      return base(command, args);
    };
  });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'Never capture from' });
  await expect(section).toContainText('No apps excluded yet.');
  await section.getByRole('button', { name: 'Exclude com.example.Vault' }).click();
  await expect(section.getByRole('listitem')).toHaveText(['com.example.Vault']);
  await section.getByRole('textbox', { name: 'App to exclude' }).fill('KeePassXC.exe');
  await section.getByRole('button', { name: 'Exclude', exact: true }).click();
  await expect(section.getByRole('listitem')).toHaveCount(2);
  await section.getByRole('button', { name: 'Stop excluding com.example.Vault' }).click();
  await expect(section.getByRole('listitem')).toHaveText(['KeePassXC.exe']);
});

test('a private session shows only unsaved items and forgets them when it ends', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await expect(page.getByRole('region', { name: 'Text category' })).toContainText('Synthetic meeting note');
  await page.getByRole('button', { name: 'Private session' }).click();
  await expect(page.getByRole('region', { name: 'Private session' })).toContainText('Nothing you copy now is saved');
  const text = page.getByRole('region', { name: 'Text category' });
  await expect(text).toContainText('Synthetic private note');
  await expect(text).not.toContainText('Synthetic meeting note');
  await text.getByRole('button', { name: 'Preview Synthetic private note' }).click();
  await expect(page.getByRole('dialog')).toContainText('Private, not saved');
  await expect(page.getByRole('dialog').getByRole('button', { name: 'Delete' })).toHaveCount(0);
  await page.getByRole('dialog').getByRole('button', { name: 'Copy' }).click();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'End private session' }).click();
  await expect(page.getByRole('region', { name: 'Private session' })).toHaveCount(0);
  await expect(text).toContainText('Synthetic meeting note');
  await expect(text).not.toContainText('Synthetic private note');
  expect(await calls(page)).toContainEqual(['copy_private', '0'.repeat(30) + '63']);
});

test('history limits can be changed and items pinned so they are always kept', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Preview Synthetic meeting note' }).click();
  await page.getByRole('dialog').getByRole('button', { name: 'Pin', exact: true }).click();
  await expect(page.getByRole('dialog').getByRole('button', { name: 'Unpin' })).toBeVisible();
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'Keep history' });
  await expect(section.getByRole('combobox', { name: 'Keep history: For' })).toHaveValue('90');
  await section.getByRole('combobox', { name: 'Keep history: For' }).selectOption('30');
  await section.getByRole('combobox', { name: 'Keep history: Up to' }).selectOption('1000');
  await expect(section.getByRole('combobox', { name: 'Keep history: Up to' })).toHaveValue('1000');
  const recorded = await calls(page);
  expect(recorded).toContainEqual(['set_pinned', '0'.repeat(31) + '1', true]);
  expect(recorded).toContainEqual(['retention', { maxDays: 30, maxItems: 1000, maxBytes: 2147483648 }]);
});

test('storage full explains how to make room', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true, captureState: 'storageFull' });
  await page.goto('/');
  await expect(page.getByRole('status', { name: 'Capture status' })).toHaveText('Storage full');
  await expect(page.getByRole('region', { name: 'Storage full' })).toContainText('Unpin or delete some items');
});

test('image items show a preview made by the restricted helper, or a clear reason', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('region', { name: 'Images category' }).getByRole('button', { name: 'Preview Image' }).click();
  const image = page.getByRole('dialog').getByRole('img', { name: 'Preview of the copied image' });
  await expect(image).toBeVisible();
  expect(await image.getAttribute('src')).toMatch(/^data:image\/png;base64,iVBORw0KGgo/);
  expect(await calls(page)).toContainEqual(['item_thumbnail', '0'.repeat(31) + '4']);

  const windows = await page.context().newPage();
  await mockCapture(windows, { captureEnabled: true, previews: false });
  await windows.goto('/');
  await windows.getByRole('region', { name: 'Images category' }).getByRole('button', { name: 'Preview Image' }).click();
  await expect(windows.getByRole('dialog')).toContainText('Image previews aren’t available on this system yet');
});

test('color items show HEX, RGB and HSL conversions', async ({ page }) => {
  await page.goto('/');
  await page.getByRole('button', { name: 'Try sample content' }).click();
  await page.getByRole('button', { name: 'Restore Colors category' }).click();
  await page.getByRole('button', { name: 'Preview Deep slate' }).click();
  const formats = page.getByRole('dialog').getByLabel('Color formats');
  await expect(formats).toContainText('#4A5061');
  await expect(formats).toContainText('rgb(74 80 97)');
  await expect(formats).toContainText('hsl(224 13% 34%)');
});

test('items can be moved to another category and kept as permanent snippets', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Preview Synthetic meeting note' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('combobox', { name: 'Move to category' }).selectOption('code');
  await expect(page.locator('.sr-only[role="status"]')).toHaveText('Moved to Code.');
  await dialog.getByRole('button', { name: 'Save as snippet' }).click();
  await expect(dialog.getByRole('button', { name: 'Remove from snippets' })).toBeVisible();
  await expect(dialog.getByRole('combobox', { name: 'Move to category' })).toHaveValue('snippets');
  const recorded = await calls(page);
  expect(recorded).toContainEqual(['update_item', '0'.repeat(31) + '1', 'code', null]);
  expect(recorded).toContainEqual(['update_item', '0'.repeat(31) + '1', 'snippets', true]);
});

test('file items list references with availability and never more', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Restore Files category' }).click();
  await page.getByRole('region', { name: 'Files category' }).getByRole('button', { name: /Preview file:/ }).click();
  const list = page.getByRole('dialog').getByRole('list', { name: 'Referenced files' });
  await expect(list.getByRole('listitem')).toHaveCount(3);
  await expect(list).toContainText('Report.pdf');
  await expect(list).toContainText('Moved or deleted');
  await expect(list).toContainText('Not checked (network or removable drive)');
});

test('code shows its language and link items show the site without fetching anything', async ({ page }) => {
  const external: string[] = [];
  page.on('request', (request) => { if (!request.url().startsWith('http://127.0.0.1:4173/')) external.push(request.url()); });
  await page.goto('/');
  await page.getByRole('button', { name: 'Try sample content' }).click();
  await page.getByRole('button', { name: 'Preview history.ts' }).click();
  await expect(page.getByRole('dialog').getByLabel('Code details')).toHaveText('JavaScript · 3 lines');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Preview settings.json' }).click();
  await expect(page.getByRole('dialog').getByLabel('Code details')).toHaveText('JSON · 4 lines');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Preview Workspace review' }).click();
  const link = page.getByRole('dialog').getByLabel('Link details');
  await expect(link).toContainText('example.org');
  await expect(link).toContainText('/review');
  await expect(link).not.toContainText('isn’t secure');
  expect(external).toEqual([]);
});

test('text can be edited, keeping the original, and stale edits are refused', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Preview Synthetic meeting note' }).click();
  const dialog = page.getByRole('dialog');
  await dialog.getByRole('button', { name: 'Edit', exact: true }).click();
  await dialog.getByRole('textbox', { name: 'Edit text' }).fill('Synthetic meeting note, with agenda');
  await dialog.getByRole('button', { name: 'Save edit' }).click();
  await expect(dialog).toContainText('Synthetic meeting note, with agenda');
  await expect(page.locator('.sr-only[role="status"]')).toHaveText('Edit saved. The original text is kept.');
  expect(await calls(page)).toContainEqual(['edit_item_text', '0'.repeat(31) + '1', 0, 'Synthetic meeting note, with agenda']);
  // A second edit from the same (now updated) view uses the new revision.
  await dialog.getByRole('button', { name: 'Edit', exact: true }).click();
  await dialog.getByRole('textbox', { name: 'Edit text' }).fill('Second edit');
  await dialog.getByRole('button', { name: 'Save edit' }).click();
  expect(await calls(page)).toContainEqual(['edit_item_text', '0'.repeat(31) + '1', 1, 'Second edit']);
});

test('arrow keys move between cards, Enter opens, ⌘C copies and / jumps to search', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  const note = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  await note.focus();
  const link = page.getByRole('button', { name: 'Preview https://example.org/review' });
  const image = page.getByRole('button', { name: 'Preview Image' });
  // Right skips the empty Code column and lands on Links, then Images.
  await page.keyboard.press('ArrowRight');
  await expect(link).toBeFocused();
  await page.keyboard.press('ArrowRight');
  await expect(image).toBeFocused();
  await page.keyboard.press('ArrowLeft');
  await expect(link).toBeFocused();
  await page.keyboard.press('ArrowLeft');
  await expect(note).toBeFocused();
  await note.focus();
  await page.keyboard.press('ControlOrMeta+c');
  await expect(page.locator('.sr-only[role="status"]')).toHaveText('Copied.');
  expect(await calls(page)).toContainEqual(['copy_item', '0'.repeat(31) + '1']);
  await page.keyboard.press('Enter');
  await expect(page.getByRole('dialog')).toContainText('Synthetic meeting note');
  await page.keyboard.press('Escape');
  await page.locator('body').click({ position: { x: 5, y: 5 } });
  await page.keyboard.press('/');
  await expect(page.getByRole('searchbox')).toBeFocused();
});

test('select several items to pin or delete them, and undo the delete', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Select', exact: true }).click();
  const note = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  const link = page.getByRole('button', { name: 'Preview https://example.org/review' });
  await note.click();
  await link.click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  const bar = page.getByRole('region', { name: 'Selected items' });
  await expect(bar).toContainText('2 selected');
  await expect(note).toHaveAttribute('aria-pressed', 'true');
  await bar.getByRole('button', { name: 'Pin', exact: true }).click();
  await page.getByRole('button', { name: 'Select', exact: true }).click();
  await note.click();
  await link.click();
  await page.getByRole('region', { name: 'Selected items' }).getByRole('button', { name: 'Delete' }).click();
  await expect(note).toHaveCount(0);
  const undo = page.getByRole('region', { name: 'Undo delete' });
  await expect(undo).toContainText('2 items deleted.');
  await undo.getByRole('button', { name: 'Undo' }).click();
  await expect(note).toBeVisible();
  const ids = ['0'.repeat(31) + '1', '0'.repeat(31) + '2'];
  const recorded = await calls(page);
  expect(recorded).toContainEqual(['pin_items', ids, true]);
  expect(recorded).toContainEqual(['delete_items', ids]);
  expect(recorded).toContainEqual(['undo_delete', ids]);
});

test('columns can be reordered and resized, and the layout is saved', async ({ page }) => {
  await mockDesktop(page, 'saved', { appearance: 'system', expandedCategories: ['text', 'code', 'links'], keepRunningInBackground: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Move Text right' }).click();
  const headings = page.locator('.category-column h2 span:first-of-type');
  await expect(headings).toHaveText(['Code', 'Text', 'Links']);
  await expect(page.getByRole('button', { name: 'Move Code left' })).toBeDisabled();
  const handle = page.getByRole('separator', { name: 'Resize Links column' });
  await handle.focus();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await expect(handle).toHaveAttribute('aria-valuenow', '286');
  const saved = () => page.evaluate(() => (window as unknown as { __savedSettings: { expandedCategories: string[]; columnWidths: Record<string, number> }[] }).__savedSettings.at(-1));
  await expect.poll(async () => (await saved())?.expandedCategories).toEqual(['code', 'text', 'links']);
  await expect.poll(async () => (await saved())?.columnWidths).toEqual({ links: 286 });
  await handle.dblclick();
  await expect.poll(async () => (await saved())?.columnWidths).toEqual({});
});

test('search can be limited to one category', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('searchbox').fill('e');
  const filters = page.getByRole('radiogroup', { name: 'Search in' });
  await expect(filters.getByRole('radio', { name: 'All' })).toHaveAttribute('aria-checked', 'true');
  await expect(page.getByRole('button', { name: 'Preview Synthetic meeting note' })).toBeVisible();
  await filters.getByRole('radio', { name: 'Links' }).click();
  await expect(page.getByRole('heading', { name: /Search results/ })).toBeVisible();
  await expect(page.getByText('In Links')).toBeVisible();
  await expect(page.getByRole('button', { name: 'Preview https://example.org/review' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Preview Synthetic meeting note' })).toHaveCount(0);
});

test('items can be grouped into collections and viewed by collection', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Preview Synthetic meeting note' }).click();
  const group = page.getByRole('dialog').getByRole('group', { name: 'Collections' });
  await group.getByRole('textbox', { name: 'New collection name' }).fill('Launch notes');
  await group.getByRole('button', { name: 'Add' }).click();
  await expect(group.getByRole('checkbox', { name: 'Launch notes' })).toBeChecked();
  await page.keyboard.press('Escape');
  const show = page.getByRole('combobox', { name: 'Show' });
  await show.selectOption({ label: 'Launch notes (1)' });
  await expect(page.getByRole('button', { name: 'Preview Synthetic meeting note' })).toBeVisible();
  await expect(page.getByRole('button', { name: 'Preview https://example.org/review' })).toHaveCount(0);
  await page.getByRole('button', { name: 'Delete collection' }).click();
  await expect(show).toHaveValue('');
  await expect(page.getByRole('button', { name: 'Preview https://example.org/review' })).toBeVisible();
  expect(await calls(page)).toContainEqual(['set_in_collection', '0'.repeat(29) + '1f4', ['0'.repeat(31) + '1'], true]);
});

test('right-click and the keyboard open a context menu with item actions', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  const note = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  await note.click({ button: 'right' });
  const menu = page.getByRole('menu', { name: 'Actions for Synthetic meeting note' });
  await expect(menu).toBeVisible();
  await expect(menu.getByRole('menuitem', { name: 'Open' })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await expect(menu.getByRole('menuitem', { name: 'Copy' })).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(menu).toHaveCount(0);
  await expect(page.locator('.sr-only[role="status"]')).toHaveText('Copied.');
  await note.focus();
  await page.keyboard.press('Shift+F10');
  await expect(menu).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(menu).toHaveCount(0);
  await note.click({ button: 'right' });
  await menu.getByRole('menuitem', { name: 'Delete' }).click();
  await expect(page.getByRole('region', { name: 'Undo delete' })).toContainText('Item deleted.');
  const recorded = await calls(page);
  expect(recorded).toContainEqual(['copy_item', '0'.repeat(31) + '1']);
  expect(recorded).toContainEqual(['delete_item', '0'.repeat(31) + '1']);
});

test('layouts can be saved, applied and deleted', async ({ page }) => {
  await mockDesktop(page, 'saved', { appearance: 'system', expandedCategories: ['text', 'code'], keepRunningInBackground: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const layouts = page.getByRole('region', { name: 'Layouts' });
  await layouts.getByRole('textbox', { name: 'Layout name' }).fill('Writing');
  await layouts.getByRole('button', { name: 'Save current layout' }).click();
  await expect(layouts.getByRole('listitem')).toContainText('Writing');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Restore Colors category' }).click();
  await expect(page.locator('.category-column')).toHaveCount(3);
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await layouts.getByRole('button', { name: 'Apply' }).click();
  await expect(page.locator('.category-column')).toHaveCount(2);
  const saved = () => page.evaluate(() => (window as unknown as { __savedSettings: { layoutPresets: unknown[]; expandedCategories: string[] }[] }).__savedSettings.at(-1));
  await expect.poll(async () => (await saved())?.layoutPresets).toEqual([{ name: 'Writing', expandedCategories: ['text', 'code'], columnWidths: {} }]);
  await layouts.getByRole('button', { name: 'Delete layout Writing' }).click();
  await expect.poll(async () => (await saved())?.layoutPresets).toEqual([]);
});

test('hostile HTML, scripts and links in clipboard items stay inert text', async ({ page }) => {
  const external: string[] = [];
  page.on('request', (request) => { if (!request.url().startsWith('http://127.0.0.1:4173/')) external.push(request.url()); });
  const dialogs: string[] = [];
  page.on('dialog', (dialog) => { dialogs.push(dialog.type()); void dialog.dismiss(); });
  const id = (n: number) => n.toString(16).padStart(32, '0');
  const now = Date.now();
  const html = '<img src="https://attacker.invalid/p.png" onerror="window.__pwned=1"><script>window.__pwned=2</script>';
  const markup = '<iframe src="https://attacker.invalid/"></iframe><svg onload="window.__pwned=3"></svg>';
  const scriptLink = 'javascript:window.__pwned=4';
  const spoofed = 'https://attacker.invalid/\u202Egnp.exe';
  await mockCapture(page, { captureEnabled: true, extraItems: [
    { id: id(70), category: 'text', preview: html, formats: ['text/html', 'text/plain'], updatedAt: now, pinned: false },
    { id: id(71), category: 'code', preview: markup, formats: ['text/plain'], updatedAt: now, pinned: false },
    { id: id(72), category: 'links', preview: scriptLink, formats: ['text/plain'], updatedAt: now, pinned: false },
    { id: id(73), category: 'links', preview: spoofed, formats: ['text/plain'], updatedAt: now, pinned: false },
  ] });
  await page.goto('/');
  for (const [n, text] of [[70, html], [71, markup], [72, scriptLink], [73, spoofed]] as const) {
    await page.locator(`[data-item-id="${id(n)}"]`).first().click();
    const dialog = page.getByRole('dialog');
    await expect(dialog).toContainText(text);
    await expect(dialog.getByRole('link')).toHaveCount(0);
    if (n === 72) await expect(dialog.getByLabel('Link details')).toHaveCount(0);
    if (n === 73) await expect(dialog.getByLabel('Link details')).toContainText('%E2%80%AE');
    await page.keyboard.press('Escape');
  }
  await expect(page.locator('script:not([src]), iframe, object, embed, [onerror], [onload], img[src*="attacker"], a[href^="javascript:"]')).toHaveCount(0);
  expect(await page.evaluate(() => (window as unknown as { __pwned?: number }).__pwned)).toBeUndefined();
  expect(dialogs).toEqual([]);
  expect(external).toEqual([]);
});

test('right-to-left and very long clipboard text read correctly without breaking the layout', async ({ page }) => {
  const id = (n: number) => n.toString(16).padStart(32, '0');
  const arabic = 'ملاحظة اجتماع تجريبية';
  const hebrew = 'הערה לדוגמה';
  const unbroken = 'x'.repeat(4000);
  await mockCapture(page, { captureEnabled: true, extraItems: [
    { id: id(80), category: 'text', preview: arabic, formats: ['text/plain'], updatedAt: Date.now(), pinned: false },
    { id: id(81), category: 'text', preview: hebrew, formats: ['text/plain'], updatedAt: Date.now(), pinned: false },
    { id: id(82), category: 'text', preview: unbroken, formats: ['text/plain'], updatedAt: Date.now(), pinned: false },
  ] });
  await page.goto('/');
  for (const n of [80, 81]) {
    const card = page.locator(`[data-item-id="${id(n)}"]`);
    expect(await card.locator('.card-content').evaluate((element) => getComputedStyle(element).direction)).toBe('rtl');
    await card.click();
    expect(await page.getByRole('dialog').locator('pre').evaluate((element) => getComputedStyle(element).direction)).toBe('rtl');
    await page.keyboard.press('Escape');
  }
  // English interface text stays left to right.
  expect(await page.locator(`[data-item-id="${id(1)}"] .card-content`).evaluate((element) => getComputedStyle(element).direction)).toBe('ltr');
  // A 4,000-character word wraps inside its card and column.
  const long = page.locator(`[data-item-id="${id(82)}"]`);
  const column = await page.getByRole('region', { name: 'Text category' }).boundingBox();
  const card = await long.boundingBox();
  expect(card!.x + card!.width).toBeLessThanOrEqual(column!.x + column!.width + 1);
  for (const part of ['.card-title', '.card-content']) {
    const box = await long.locator(part).boundingBox();
    expect(box!.x + box!.width).toBeLessThanOrEqual(card!.x + card!.width);
  }
  await long.click();
  const text = await page.getByRole('dialog').locator('pre').evaluate((pre) => pre.scrollWidth <= pre.clientWidth + 1);
  expect(text).toBe(true);
});

test('a global shortcut can be chosen, refused with a reason, turned off, and Atriveo can open at login', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'Open Atriveo from anywhere' });
  await expect(section).toContainText('Choose a shortcut');
  await section.getByRole('button', { name: 'Choose shortcut' }).click();
  await expect(section).toContainText('Press the keys you want');
  await page.keyboard.press('Shift+KeyJ');
  await expect(section.getByRole('alert')).toContainText('Add ⌘, Control or Option');
  await section.getByRole('button', { name: 'Choose shortcut' }).click();
  await page.keyboard.press('Meta+KeyC');
  await expect(section.getByRole('alert')).toContainText('already use that shortcut');
  await section.getByRole('button', { name: 'Choose shortcut' }).click();
  await page.keyboard.press('Shift+Alt+KeyK');
  await expect(section.getByRole('button', { name: '⇧⌥K' })).toBeVisible();
  await expect(section).toContainText('Press it in any app');
  await expect(section.getByRole('alert')).toHaveCount(0);
  // Escape cancels recording without changing the shortcut or closing settings.
  await section.getByRole('button', { name: '⇧⌥K' }).click();
  await page.keyboard.press('Escape');
  await expect(section.getByRole('button', { name: '⇧⌥K' })).toBeVisible();
  await section.getByRole('button', { name: 'Turn off' }).click();
  await expect(section.getByRole('button', { name: 'Choose shortcut' })).toBeVisible();
  expect(await calls(page)).toEqual(expect.arrayContaining([
    ['summon_shortcut', 'Shift+KeyJ'], ['summon_shortcut', 'Super+KeyC'], ['summon_shortcut', 'Shift+Alt+KeyK'], ['summon_shortcut', null],
  ]));

  const login = page.getByRole('region', { name: 'Open at login' });
  await expect(login).toContainText('starts quietly in the menu bar');
  await login.getByRole('switch', { name: 'Open Atriveo at login' }).check();
  await expect(login.getByRole('switch', { name: 'Open Atriveo at login' })).toBeChecked();
  expect(await calls(page)).toContainEqual(['launch_at_login', true]);
});

test('a backup needs a long, repeated passphrase and reports what it saved', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  await expect(page.getByRole('dialog')).toContainText('saved only while capture is on');
  await expect(page.getByRole('dialog')).not.toContainText('Your clipboard is untouched');
  const section = page.getByRole('region', { name: 'Backup' });
  await section.getByRole('button', { name: 'Back up…' }).click();
  const passphrase = section.getByLabel('Passphrase', { exact: true });
  const repeated = section.getByLabel('Repeat passphrase');
  const save = section.getByRole('button', { name: 'Choose where to save…' });
  await expect(passphrase).toBeFocused();
  await expect(passphrase).toHaveAttribute('type', 'password');
  await passphrase.fill('eleven char');
  await repeated.fill('eleven char');
  await expect(save).toBeDisabled();
  await passphrase.fill('synthetic passphrase');
  await expect(section).toContainText('don’t match yet');
  await expect(save).toBeDisabled();
  await repeated.fill('synthetic passphrase');
  await section.getByLabel('Show passphrase').check();
  await expect(passphrase).toHaveAttribute('type', 'text');
  await save.click();
  await expect(section.getByRole('status')).toContainText('Backed up 4 items. Keep the passphrase somewhere safe. 1 attachment was already missing');
  await expect(passphrase).toHaveCount(0);
  expect(await calls(page)).toEqual([['create_backup', { protocolVersion: 1, passphrase: 'synthetic passphrase' }]]);

  // Cancelling the file dialog keeps the form; the passphrase is never kept after leaving it.
  await section.getByRole('button', { name: 'Back up…' }).click();
  await expect(passphrase).toHaveValue('');
  await passphrase.fill('synthetic cancelled');
  await repeated.fill('synthetic cancelled');
  await save.click();
  await expect(save).toBeEnabled();
  await expect(section.getByRole('status')).toHaveText('');
  expect(await page.evaluate(() => [localStorage.length, sessionStorage.length])).toEqual([0, 0]);
});

test('accented passphrases are sent in one form whichever way they were typed', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'Backup' });
  await section.getByRole('button', { name: 'Back up…' }).click();
  await section.getByLabel('Passphrase', { exact: true }).fill('synthe\u0301tic passphrase');
  await section.getByLabel('Repeat passphrase').fill('synth\u00e9tic passphrase');
  await section.getByRole('button', { name: 'Choose where to save…' }).click();
  await expect(section.getByRole('status')).toContainText('Backed up');
  expect(await calls(page)).toEqual([['create_backup', { protocolVersion: 1, passphrase: 'synth\u00e9tic passphrase' }]]);
});

test('restoring replaces what is shown, and the earlier history can be switched to or deleted', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await expect(page.getByRole('button', { name: 'Preview Synthetic meeting note' })).toBeVisible();
  await page.getByRole('button', { name: 'Workspace settings', exact: true }).click();
  const section = page.getByRole('region', { name: 'Backup' });
  await expect(section.getByRole('button', { name: 'Switch to it' })).toHaveCount(0);
  await section.getByRole('button', { name: 'Restore…' }).click();
  await expect(section).toContainText('Your current history stays on this device so you can switch back.');
  const passphrase = section.getByLabel('Passphrase', { exact: true });
  await passphrase.fill('synthetic wrong one');
  await section.getByRole('button', { name: 'Choose backup…' }).click();
  await expect(section.getByRole('status')).toContainText('doesn’t open this backup. Nothing was changed.');
  await passphrase.fill('synthetic passphrase');
  await section.getByRole('button', { name: 'Choose backup…' }).click();
  await expect(section.getByRole('status')).toContainText('Restored 1 item. Some items are older or larger');
  await expect(page.locator('html')).toHaveAttribute('data-theme', 'dark');
  await expect(page.locator('[data-item-id]')).toHaveText([/Synthetic restored note/]);

  await section.getByRole('button', { name: 'Restore…' }).click();
  await expect(section).toContainText('kept from an earlier restore will be deleted');
  await section.getByRole('button', { name: 'Cancel' }).click();

  await section.getByRole('button', { name: 'Switch to it' }).click();
  await expect(page.locator('[data-item-id]')).toHaveText([/Synthetic earlier note/]);
  await section.getByRole('button', { name: 'Delete it…' }).click();
  await expect(section).toContainText('permanently deleted from this device');
  await section.getByRole('button', { name: 'Delete it', exact: true }).click();
  await expect(section.getByRole('button', { name: 'Switch to it' })).toHaveCount(0);
  expect((await calls(page) as unknown[][]).slice(1)).toEqual([
    ['restore_backup', { protocolVersion: 1, confirmation: 'replace-history', passphrase: 'synthetic passphrase' }],
    ['other_history', { protocolVersion: 1, action: 'switch-history' }],
    ['other_history', { protocolVersion: 1, action: 'remove-other-history' }],
  ]);
});

/** Change what the pretend OS reports, as if the user had used other apps. */
async function setPaste(page: Page, next: Record<string, unknown>) {
  await page.evaluate(async (value) => {
    Object.assign((window as unknown as { __paste: object }).__paste, value);
    window.dispatchEvent(new Event('focus'));
    // Let the app read the new target before the test acts on it.
    await new Promise((resolve) => setTimeout(resolve, 100));
  }, next);
}

test('paste names its target, works from the menu, details and keyboard, and is sent once', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  const card = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  const id = await card.getAttribute('data-item-id');
  await card.click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Paste into TextEdit' }).click();
  await expect(page.locator('span[role="status"].sr-only')).toHaveText('Sent to TextEdit.');
  await card.click();
  await page.getByRole('dialog').getByRole('button', { name: 'Paste into TextEdit' }).click();
  await expect(page.getByRole('dialog')).toHaveCount(0);
  await card.focus();
  await page.keyboard.press('ControlOrMeta+Enter');
  await expect.poll(async () => (await calls(page) as unknown[]).length).toBe(3);
  await expect(page.getByRole('dialog')).toHaveCount(0);
  const request = { protocolVersion: 1, id, target: 3, private: false };
  expect(await calls(page)).toEqual([['paste_item', request], ['paste_item', request], ['paste_item', request]]);
});

test('paste asks for permission only when chosen, and copying still works without it', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  await setPaste(page, { permitted: false });
  const card = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  await expect(page.getByRole('region', { name: 'Permission to paste' })).toHaveCount(0);
  await card.focus();
  await page.keyboard.press('ControlOrMeta+Enter');
  const panel = page.getByRole('region', { name: 'Permission to paste' });
  await expect(panel).toContainText('Copying works without it.');
  expect(await calls(page)).toEqual([]);
  await panel.getByRole('button', { name: 'Allow…' }).click();
  await expect(panel).toHaveCount(0);
  expect(await calls(page)).toEqual([['paste_target', { protocolVersion: 1, requestPermission: true }]]);
});

test('a paste that did not happen is explained and never retried', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  const card = page.getByRole('button', { name: 'Preview Synthetic meeting note' });
  for (const [problem, text] of [
    ['targetChanged', 'You used another app in the meantime, so nothing was pasted.'],
    ['notInFront', 'TextEdit didn’t come to the front, so nothing was pasted. The item is on your clipboard.'],
    ['notAllowed', 'Windows doesn’t let Atriveo type into TextEdit'],
    ['clipboardChanged', 'Something else was copied at the same moment'],
  ]) {
    await setPaste(page, { problem });
    await card.focus();
    await page.keyboard.press('ControlOrMeta+Enter');
    await expect(page.getByRole('alert')).toContainText(text!);
  }
  expect(await calls(page)).toHaveLength(4);
  await page.getByRole('button', { name: 'Dismiss' }).click();
  await expect(page.getByRole('alert')).toHaveCount(0);

  await setPaste(page, { target: null });
  await card.focus();
  await page.keyboard.press('ControlOrMeta+Enter');
  await expect(page.getByRole('alert')).toContainText('Open the app you want to paste into');
  expect(await calls(page)).toHaveLength(4);
});

test('a paste queue keeps the picked order, pauses when the app changes and can be skipped or cancelled', async ({ page }) => {
  await mockCapture(page, { captureEnabled: true });
  await page.goto('/');
  const cards = page.locator('[data-item-id]');
  await expect(cards).not.toHaveCount(0);
  const ids = (await cards.evaluateAll((all) => all.map((card) => card.getAttribute('data-item-id')))).slice(0, 3);
  expect(ids).toHaveLength(3);
  const order = [ids[2]!, ids[0]!, ids[1]!];
  const pick = async () => {
    await page.getByRole('button', { name: 'Select', exact: true }).click();
    for (const id of order) await page.locator(`[data-item-id="${id}"]`).click();
    await page.getByRole('button', { name: 'Paste in order' }).click();
  };
  await pick();
  const queue = page.getByRole('region', { name: 'Paste queue' });
  await expect(queue).toContainText('1 of 3');
  expect(await calls(page)).toEqual([]);
  await queue.getByRole('button', { name: 'Paste next into TextEdit' }).click();
  await expect(queue).toContainText('2 of 3');

  // Looking at another app and coming back is fine; a different app pauses it.
  await setPaste(page, { target: { token: 5, app: '70:0', name: 'TextEdit' } });
  await expect(queue.getByRole('button', { name: 'Paste next into TextEdit' })).toBeEnabled();
  await setPaste(page, { target: { token: 6, app: '81:0', name: 'Mail' } });
  await expect(queue).toContainText('Paused: this queue was going to TextEdit, but you were just in Mail.');
  await expect(queue.getByRole('button', { name: /^Paste next/ })).toHaveCount(0);
  await page.locator(`[data-item-id="${order[0]}"]`).focus();
  await page.keyboard.press('ControlOrMeta+Enter');
  expect(await calls(page)).toHaveLength(1);
  await queue.getByRole('button', { name: 'Continue in Mail' }).click();

  // A refused paste keeps the item at the front of the queue.
  await setPaste(page, { problem: 'notInFront' });
  await queue.getByRole('button', { name: 'Paste next into Mail' }).click();
  await expect(page.getByRole('alert')).toContainText('Mail didn’t come to the front');
  await expect(queue).toContainText('2 of 3');
  await queue.getByRole('button', { name: 'Paste next into Mail' }).click();
  await expect(queue).toContainText('3 of 3');
  await queue.getByRole('button', { name: 'Skip' }).click();
  await expect(queue).toHaveCount(0);
  expect((await calls(page) as [string, { id: string; target: number }][]).map(([, request]) => [request.id, request.target])).toEqual([[order[0], 3], [order[1], 6], [order[1], 6]]);

  await pick();
  await queue.getByRole('button', { name: 'Cancel queue' }).click();
  await expect(queue).toHaveCount(0);
  expect(await calls(page)).toHaveLength(3);
});
