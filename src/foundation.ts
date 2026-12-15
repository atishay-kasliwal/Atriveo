import { invoke, isTauri } from '@tauri-apps/api/core';
import { CATEGORY_IDS, type Appearance, type CategoryId } from './model';

export interface FoundationStatus {
  protocolVersion: 1;
  appVersion: string;
  platform: string;
  mode: 'foundation';
  clipboardAccess: false;
  persistentPayloads: false;
  externalProcessing: false;
}

const browserStatus: FoundationStatus = {
  protocolVersion: 1,
  appVersion: '0.1.0',
  platform: 'browser',
  mode: 'foundation',
  clipboardAccess: false,
  persistentPayloads: false,
  externalProcessing: false,
};

export async function readFoundationStatus(): Promise<FoundationStatus> {
  if (!isTauri()) return browserStatus;
  const result = await invoke<unknown>('foundation_status', { request: { protocolVersion: 1 } });
  if (
    typeof result !== 'object' || result === null ||
    !('protocolVersion' in result) || result.protocolVersion !== 1 ||
    !('mode' in result) || result.mode !== 'foundation' ||
    !('clipboardAccess' in result) || result.clipboardAccess !== false ||
    !('persistentPayloads' in result) || result.persistentPayloads !== false ||
    !('externalProcessing' in result) || result.externalProcessing !== false ||
    !('appVersion' in result) || typeof result.appVersion !== 'string' ||
    !('platform' in result) || typeof result.platform !== 'string'
  ) throw new Error('Foundation status could not be verified.');
  return result as FoundationStatus;
}

export interface WorkspaceSettings {
  appearance: Appearance;
  expandedCategories: readonly CategoryId[];
  keepRunningInBackground: boolean;
  captureEnabled: boolean;
  /** Custom column widths in pixels (200–800) by category. */
  columnWidths: Partial<Record<CategoryId, number>>;
  /** Saved named layouts (at most 10). */
  layoutPresets: LayoutPreset[];
  /** Global shortcut that brings Atriveo forward, or null when off. Changed only through `summonShortcut`. */
  summonShortcut: string | null;
}

export interface LayoutPreset {
  name: string;
  expandedCategories: CategoryId[];
  columnWidths: Partial<Record<CategoryId, number>>;
}

/** Content-free storage state reported by the core. `browser` means no native store. */
export type SettingsStorage = 'saved' | 'firstRun' | 'recovered' | 'unavailable' | 'browser';

export interface SettingsResult {
  settings: WorkspaceSettings;
  storage: SettingsStorage;
}

const STORAGE_STATES: readonly string[] = ['saved', 'firstRun', 'recovered', 'unavailable'];

const validShortcut = (value: unknown): value is string => typeof value === 'string' && value.length > 0 && value.length <= 64 && /^[A-Za-z0-9+]+$/.test(value);

export type ShortcutProblem = 'invalid' | 'needsModifier' | 'reserved' | 'inUse';
export interface ShortcutState { shortcut: string | null; active: boolean; problem: ShortcutProblem | null }

/** Read the summon shortcut, or change it (`null` turns it off). */
export async function summonShortcut(change?: { shortcut: string | null }): Promise<ShortcutState> {
  const result = await invoke<unknown>('summon_shortcut', { request: { protocolVersion: 1, change: change !== undefined, shortcut: change?.shortcut ?? null } });
  const { protocolVersion, shortcut, active, problem } = (result ?? {}) as Record<string, unknown>;
  const problems: readonly unknown[] = ['invalid', 'needsModifier', 'reserved', 'inUse'];
  if (protocolVersion !== 1 || (shortcut !== null && !validShortcut(shortcut)) || typeof active !== 'boolean' || (problem !== null && !problems.includes(problem))) throw new Error('Shortcut could not be verified.');
  return { shortcut: shortcut as string | null, active, problem: problem as ShortcutProblem | null };
}

/** Read whether Atriveo opens at login, or turn it on or off. */
export async function launchAtLogin(enabled?: boolean): Promise<{ enabled: boolean; available: boolean }> {
  const result = await invoke<unknown>('launch_at_login', { request: { protocolVersion: 1, enabled: enabled ?? null } });
  const { protocolVersion, enabled: on, available } = (result ?? {}) as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof on !== 'boolean' || typeof available !== 'boolean') throw new Error('Login setting could not be verified.');
  return { enabled: on, available };
}

const MODIFIER_CODES = ['ShiftLeft', 'ShiftRight', 'ControlLeft', 'ControlRight', 'AltLeft', 'AltRight', 'MetaLeft', 'MetaRight', 'OSLeft', 'OSRight'];

/** Shortcut text for a key press, or null while only modifiers are held. */
export function shortcutFromEvent(event: { code: string; shiftKey: boolean; ctrlKey: boolean; altKey: boolean; metaKey: boolean }): string | null {
  if (!event.code || MODIFIER_CODES.includes(event.code)) return null;
  const parts = [event.shiftKey && 'Shift', event.ctrlKey && 'Control', event.altKey && 'Alt', event.metaKey && 'Super'].filter(Boolean);
  return [...parts, event.code].join('+');
}

/** Readable shortcut, for example `shift+super+KeyK` → `⇧⌘K` on macOS or `Shift+Win+K` on Windows. */
export function shortcutLabel(shortcut: string, mac: boolean): string {
  const names: Record<string, [string, string]> = { shift: ['⇧', 'Shift'], control: ['⌃', 'Ctrl'], alt: ['⌥', 'Alt'], super: ['⌘', 'Win'] };
  const parts = shortcut.split('+');
  const key = (parts.pop() ?? '').replace(/^Key|^Digit/, '').replace(/^Arrow/, '');
  const mods = parts.map((part) => names[part.toLowerCase()]?.[mac ? 0 : 1] ?? part);
  return mac ? `${mods.join('')}${key}` : [...mods, key].join('+');
}

function verifySettings(result: unknown): SettingsResult {
  const fail = () => { throw new Error('Workspace settings could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, settings, storage } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof storage !== 'string' || !STORAGE_STATES.includes(storage)) return fail();
  if (typeof settings !== 'object' || settings === null) return fail();
  const { appearance, expandedCategories, keepRunningInBackground, captureEnabled, columnWidths, layoutPresets, summonShortcut } = settings as Record<string, unknown>;
  if (summonShortcut !== undefined && summonShortcut !== null && !validShortcut(summonShortcut)) return fail();
  const presets = (layoutPresets ?? []) as unknown[];
  const validWidths = (value: unknown) => typeof value === 'object' && value !== null && Object.entries(value).every(([key, width]) => (CATEGORY_IDS as readonly string[]).includes(key) && typeof width === 'number' && width >= 200 && width <= 800);
  if (!Array.isArray(presets) || presets.length > 10 || !presets.every((preset) => {
    const { name, expandedCategories: ids, columnWidths: w } = (preset ?? {}) as Record<string, unknown>;
    return typeof name === 'string' && name.length > 0 && name.length <= 40 && Array.isArray(ids) && ids.length > 0 && ids.every((id) => (CATEGORY_IDS as readonly unknown[]).includes(id)) && (w === undefined || validWidths(w));
  })) return fail();
  const widths = (columnWidths ?? {}) as Record<string, unknown>;
  if (typeof widths !== 'object' || widths === null || !Object.entries(widths).every(([key, value]) => (CATEGORY_IDS as readonly string[]).includes(key) && typeof value === 'number' && value >= 200 && value <= 800)) return fail();
  if (!['system', 'light', 'dark'].includes(appearance as string)) return fail();
  if (typeof keepRunningInBackground !== 'boolean' || typeof captureEnabled !== 'boolean') return fail();
  if (!Array.isArray(expandedCategories) || expandedCategories.length === 0 || expandedCategories.length > CATEGORY_IDS.length) return fail();
  const categories = expandedCategories as unknown[];
  if (!categories.every((id, index) => (CATEGORY_IDS as readonly unknown[]).includes(id) && categories.indexOf(id) === index)) return fail();
  return {
    settings: { appearance: appearance as Appearance, expandedCategories: categories as CategoryId[], keepRunningInBackground, captureEnabled, columnWidths: widths as Partial<Record<CategoryId, number>>, layoutPresets: (presets as LayoutPreset[]).map((preset) => ({ ...preset, columnWidths: preset.columnWidths ?? {} })), summonShortcut: (summonShortcut as string | null | undefined) ?? null },
    storage: storage as SettingsStorage,
  };
}

export async function readSettings(): Promise<SettingsResult | null> {
  if (!isTauri()) return null;
  return verifySettings(await invoke<unknown>('read_settings', { request: { protocolVersion: 1 } }));
}

export async function saveSettings(settings: WorkspaceSettings): Promise<SettingsResult> {
  return verifySettings(await invoke<unknown>('save_settings', { request: { protocolVersion: 1, settings } }));
}

export type HistoryHealth = 'ready' | 'created' | 'keysMissing' | 'damaged' | 'newerVersion' | 'keystoreUnavailable' | 'unavailable';

export interface HistoryStatus {
  health: HistoryHealth;
  encrypted: true;
  itemCount: number | null;
  /** The history from before the last restore is still on this device. */
  otherHistory: boolean;
}

const HEALTH: readonly string[] = ['ready', 'created', 'keysMissing', 'damaged', 'newerVersion', 'keystoreUnavailable', 'unavailable'];

function verifyHistory(result: unknown): HistoryStatus {
  const fail = () => { throw new Error('History status could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, health, encrypted, itemCount, otherHistory } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof health !== 'string' || !HEALTH.includes(health) || encrypted !== true) return fail();
  if (itemCount !== null && !(typeof itemCount === 'number' && Number.isSafeInteger(itemCount) && itemCount >= 0)) return fail();
  return { health: health as HistoryHealth, encrypted: true, itemCount: itemCount as number | null, otherHistory: otherHistory === true };
}

/** `null` in the browser preview, where there is no native history store. */
export async function readHistoryStatus(): Promise<HistoryStatus | null> {
  if (!isTauri()) return null;
  return verifyHistory(await invoke<unknown>('history_status', { request: { protocolVersion: 1 } }));
}

export async function deleteAllHistory(): Promise<HistoryStatus> {
  return verifyHistory(await invoke<unknown>('delete_all_history', { request: { protocolVersion: 1, confirmation: 'delete-all-history' } }));
}

export async function setAsideHistory(): Promise<HistoryStatus> {
  return verifyHistory(await invoke<unknown>('set_aside_history', { request: { protocolVersion: 1, confirmation: 'set-aside-history' } }));
}

export type BackupProblem = 'cancelled' | 'busy' | 'weakPassphrase' | 'wrongPassphrase' | 'notABackup' | 'newerVersion' | 'damaged' | 'historyChanged' | 'failed';
const BACKUP_PROBLEMS: readonly unknown[] = ['cancelled', 'busy', 'weakPassphrase', 'wrongPassphrase', 'notABackup', 'newerVersion', 'damaged', 'historyChanged', 'failed'];

/** Counts and codes only; the core never reports where a backup is. */
export interface BackupResult { problem: BackupProblem | null; items: number; unavailable: number; limitsLifted: boolean }

function verifyBackup(result: unknown): BackupResult {
  const { protocolVersion, problem, items, unavailable, limitsLifted } = (result ?? {}) as Record<string, unknown>;
  const isCount = (value: unknown): value is number => Number.isSafeInteger(value) && (value as number) >= 0;
  if (protocolVersion !== 1 || (problem !== null && !BACKUP_PROBLEMS.includes(problem)) || !isCount(items) || !isCount(unavailable) || typeof limitsLifted !== 'boolean') throw new Error('Backup result could not be verified.');
  return { problem: problem as BackupProblem | null, items, unavailable, limitsLifted };
}

/** Ask the core to save an encrypted backup; it shows the save dialog. */
export async function createBackup(passphrase: string): Promise<BackupResult> {
  return verifyBackup(await invoke<unknown>('create_backup', { request: { protocolVersion: 1, passphrase } }));
}

/** Ask the core to restore a backup; it shows the open dialog. */
export async function restoreBackup(passphrase: string): Promise<BackupResult> {
  return verifyBackup(await invoke<unknown>('restore_backup', { request: { protocolVersion: 1, confirmation: 'replace-history', passphrase } }));
}

/** Switch to, or permanently delete, the history kept from before a restore. */
export async function otherHistory(action: 'switch-history' | 'remove-other-history'): Promise<HistoryStatus> {
  return verifyHistory(await invoke<unknown>('other_history', { request: { protocolVersion: 1, action } }));
}

const PASTE_PROBLEMS = ['permissionNeeded', 'noTarget', 'targetChanged', 'notAllowed', 'keysHeld', 'notInFront', 'clipboardChanged', 'failed'] as const;
export type PasteProblem = (typeof PASTE_PROBLEMS)[number];

/** The app in front before Atriveo. `token` changes when another app was used
 *  since; `app` stays the same for the same app (on Windows, window). */
export interface PasteTarget { token: number; app: string; name: string }
export interface PasteStatus { target: PasteTarget | null; permitted: boolean }

/** Which app a paste would go to, optionally asking for permission first. */
export async function pasteTarget(requestPermission = false): Promise<PasteStatus> {
  const result = (await invoke<unknown>('paste_target', { request: { protocolVersion: 1, requestPermission } })) as Record<string, unknown> | null;
  const target = result?.target as Record<string, unknown> | null | undefined;
  if (result?.protocolVersion !== 1 || typeof result.permitted !== 'boolean' || (target !== null && (!Number.isSafeInteger(target?.token) || typeof target?.app !== 'string' || typeof target.name !== 'string' || target.name === ''))) throw new Error('Paste target could not be verified.');
  return { target: target as PasteTarget | null, permitted: result.permitted };
}

/** Paste an item's text into the target the user saw. Never retried. */
export async function pasteItem(id: string, target: number, isPrivate: boolean): Promise<{ problem: PasteProblem | null; copied: boolean }> {
  const result = (await invoke<unknown>('paste_item', { request: { protocolVersion: 1, id, target, private: isPrivate } })) as Record<string, unknown> | null;
  if (result?.protocolVersion !== 1 || (result.problem !== null && !(PASTE_PROBLEMS as readonly unknown[]).includes(result.problem)) || typeof result.copied !== 'boolean') throw new Error('Paste result could not be verified.');
  return { problem: result.problem as PasteProblem | null, copied: result.copied };
}

export type CaptureState = 'off' | 'on' | 'paused' | 'permissionNeeded' | 'historyUnavailable' | 'storageFull';

export interface CaptureStatus {
  state: CaptureState;
  stored: number;
  skipped: number;
  historyRevision: number;
  platform: string;
  private: boolean;
  privateCount: number;
}

const CAPTURE_STATES: readonly string[] = ['off', 'on', 'paused', 'permissionNeeded', 'historyUnavailable', 'storageFull'];
const count = (value: unknown) => typeof value === 'number' && Number.isSafeInteger(value) && value >= 0;

function verifyCapture(result: unknown): CaptureStatus {
  const fail = () => { throw new Error('Capture status could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, state, stored, skipped, historyRevision, platform, private: isPrivate, privateCount } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof state !== 'string' || !CAPTURE_STATES.includes(state)) return fail();
  if (!count(stored) || !count(skipped) || !count(historyRevision) || typeof platform !== 'string') return fail();
  if (typeof isPrivate !== 'boolean' || !count(privateCount)) return fail();
  return { state: state as CaptureState, stored: stored as number, skipped: skipped as number, historyRevision: historyRevision as number, platform: platform as string, private: isPrivate, privateCount: privateCount as number };
}

export async function readCaptureStatus(): Promise<CaptureStatus | null> {
  if (!isTauri()) return null;
  return verifyCapture(await invoke<unknown>('capture_status', { request: { protocolVersion: 1 } }));
}

export async function setCapture(change: { enabled?: boolean; paused?: boolean; private?: boolean }): Promise<CaptureStatus> {
  return verifyCapture(await invoke<unknown>('set_capture', { request: { protocolVersion: 1, enabled: change.enabled ?? null, paused: change.paused ?? null, private: change.private ?? null } }));
}

/** Items from the current private session; they exist only in memory. */
export async function listPrivate(): Promise<HistoryItem[]> {
  const items = verifyItems(await invoke<unknown>('list_private', { request: { protocolVersion: 1 } }));
  return items;
}

export async function readPrivateText(id: string): Promise<{ text: string | null; truncated: boolean }> {
  const result = await invoke<unknown>('read_private_text', { request: { protocolVersion: 1, id } });
  const { protocolVersion, text, truncated } = (result ?? {}) as Record<string, unknown>;
  if (protocolVersion !== 1 || (text !== null && typeof text !== 'string') || typeof truncated !== 'boolean') throw new Error('Item could not be verified.');
  return { text: text as string | null, truncated };
}

export async function copyPrivate(id: string): Promise<boolean> {
  return (await invoke<unknown>('copy_private', { request: { protocolVersion: 1, id } })) === true;
}

export interface HistoryItem {
  id: string;
  category: CategoryId;
  preview: string | null;
  formats: string[];
  updatedAt: number;
  pinned: boolean;
  permanent: boolean;
  revision: number;
}

const ITEM_ID = /^[0-9a-f]{32}$/;

function verifyItems(result: unknown): HistoryItem[] {
  const fail = () => { throw new Error('History could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, items } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || !Array.isArray(items) || items.length > 100) return fail();
  return items.map((raw: unknown) => {
    if (typeof raw !== 'object' || raw === null) return fail();
    const { id, category, preview, formats, updatedAt, pinned, permanent, revision } = raw as Record<string, unknown>;
    if (typeof id !== 'string' || !ITEM_ID.test(id)) return fail();
    if (!(CATEGORY_IDS as readonly unknown[]).includes(category)) return fail();
    if (preview !== null && typeof preview !== 'string') return fail();
    if (!Array.isArray(formats) || !formats.every((f) => typeof f === 'string')) return fail();
    if (!count(updatedAt) || (pinned !== undefined && typeof pinned !== 'boolean') || (permanent !== undefined && typeof permanent !== 'boolean')) return fail();
    if (revision !== undefined && !count(revision)) return fail();
    return { id, category: category as CategoryId, preview: preview as string | null, formats: formats as string[], updatedAt: updatedAt as number, pinned: pinned === true, permanent: permanent === true, revision: (revision as number | undefined) ?? 0 };
  });
}

export async function listHistory(options: { category?: CategoryId; query?: string; collection?: string }): Promise<HistoryItem[]> {
  return verifyItems(await invoke<unknown>('list_history', { request: { protocolVersion: 1, category: options.category ?? null, query: options.query ?? null, limit: 100, collection: options.collection ?? null } }));
}

export async function readItemText(id: string): Promise<{ text: string | null; truncated: boolean }> {
  const result = await invoke<unknown>('read_item_text', { request: { protocolVersion: 1, id } });
  const { protocolVersion, text, truncated } = (result ?? {}) as Record<string, unknown>;
  if (protocolVersion !== 1 || (text !== null && typeof text !== 'string') || typeof truncated !== 'boolean') throw new Error('Item could not be verified.');
  return { text: text as string | null, truncated };
}

export async function copyItem(id: string): Promise<boolean> {
  return (await invoke<unknown>('copy_item', { request: { protocolVersion: 1, id } })) === true;
}

export async function deleteItem(id: string): Promise<boolean> {
  return (await invoke<unknown>('delete_item', { request: { protocolVersion: 1, id } })) === true;
}

export interface Exclusions {
  apps: string[];
  recentSources: string[];
}

function verifyExclusions(result: unknown): Exclusions {
  const fail = () => { throw new Error('Exclusions could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, apps, recentSources } = result as Record<string, unknown>;
  const strings = (value: unknown) => Array.isArray(value) && value.length <= 500 && value.every((s) => typeof s === 'string' && s.length <= 200);
  if (protocolVersion !== 1 || !strings(apps) || !strings(recentSources)) return fail();
  return { apps: apps as string[], recentSources: recentSources as string[] };
}

export async function listExclusions(): Promise<Exclusions> {
  return verifyExclusions(await invoke<unknown>('list_exclusions', { request: { protocolVersion: 1 } }));
}

export async function setExclusion(app: string, excluded: boolean): Promise<Exclusions> {
  return verifyExclusions(await invoke<unknown>('set_exclusion', { request: { protocolVersion: 1, app, excluded } }));
}

/** How much history to keep; 0 means no limit. Pinned items are always kept. */
export interface Retention {
  maxDays: number;
  maxItems: number;
  maxBytes: number;
}

function verifyRetention(result: unknown): Retention {
  const fail = () => { throw new Error('Retention could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, retention } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof retention !== 'object' || retention === null) return fail();
  const { maxDays, maxItems, maxBytes } = retention as Record<string, unknown>;
  if (!count(maxDays) || !count(maxItems) || !count(maxBytes)) return fail();
  return { maxDays: maxDays as number, maxItems: maxItems as number, maxBytes: maxBytes as number };
}

export async function readRetention(): Promise<Retention> {
  return verifyRetention(await invoke<unknown>('retention', { request: { protocolVersion: 1, retention: null } }));
}

export async function saveRetention(retention: Retention): Promise<Retention> {
  return verifyRetention(await invoke<unknown>('retention', { request: { protocolVersion: 1, retention } }));
}

export async function setPinned(id: string, pinned: boolean): Promise<boolean> {
  return (await invoke<unknown>('set_pinned', { request: { protocolVersion: 1, id, pinned } })) === pinned;
}

export type ThumbnailReason = 'unsupportedFormat' | 'tooLarge' | 'unavailableOnPlatform' | 'failed';

/** A preview decoded by the restricted helper: a small re-encoded PNG. */
export async function itemThumbnail(id: string): Promise<{ dataUrl: string | null; reason: ThumbnailReason | null }> {
  const result = await invoke<unknown>('item_thumbnail', { request: { protocolVersion: 1, id } });
  const { protocolVersion, pngBase64, reason } = (result ?? {}) as Record<string, unknown>;
  const reasons: readonly unknown[] = ['unsupportedFormat', 'tooLarge', 'unavailableOnPlatform', 'failed'];
  const validBase64 = typeof pngBase64 === 'string' && pngBase64.length <= 3_000_000 && /^[A-Za-z0-9+/]+={0,2}$/.test(pngBase64) && pngBase64.startsWith('iVBORw0KGgo');
  if (protocolVersion !== 1 || (pngBase64 !== null && !validBase64) || (reason !== null && !reasons.includes(reason))) throw new Error('Preview could not be verified.');
  return { dataUrl: validBase64 ? `data:image/png;base64,${pngBase64}` : null, reason: reason as ThumbnailReason | null };
}

/** Move an item to another category, or keep it as a permanent snippet. */
export async function updateItem(id: string, change: { category?: CategoryId; permanent?: boolean }): Promise<boolean> {
  return (await invoke<unknown>('update_item', { request: { protocolVersion: 1, id, category: change.category ?? null, permanent: change.permanent ?? null } })) === true;
}

export interface FileReference {
  name: string;
  folder: string;
  availability: 'available' | 'missing' | 'notChecked';
}

/** File references for an item; availability checked locally only. */
export async function itemFiles(id: string): Promise<FileReference[]> {
  const result = await invoke<unknown>('item_files', { request: { protocolVersion: 1, id } });
  const { protocolVersion, files } = (result ?? {}) as Record<string, unknown>;
  const states: readonly unknown[] = ['available', 'missing', 'notChecked'];
  const valid = Array.isArray(files) && files.length <= 200 && files.every((f) => typeof f === 'object' && f !== null
    && typeof (f as FileReference).name === 'string' && typeof (f as FileReference).folder === 'string' && states.includes((f as FileReference).availability));
  if (protocolVersion !== 1 || !valid) throw new Error('File references could not be verified.');
  return files as FileReference[];
}

/** Replace an item's text. Returns the new revision, or null on conflict. */
export async function editItemText(id: string, revision: number, text: string): Promise<number | null> {
  const result = await invoke<unknown>('edit_item_text', { request: { protocolVersion: 1, id, revision, text } });
  const { protocolVersion, revision: next } = (result ?? {}) as Record<string, unknown>;
  if (protocolVersion !== 1 || (next !== null && !count(next))) throw new Error('Edit could not be verified.');
  return next as number | null;
}

const bulk = async (command: string, ids: string[], extra: Record<string, unknown> = {}): Promise<number> => {
  const result = await invoke<unknown>(command, { request: { protocolVersion: 1, ids, pinned: null, ...extra } });
  if (!count(result)) throw new Error('Bulk result could not be verified.');
  return result as number;
};
/** Delete items; restorable with undoDelete for a short window. */
export const deleteItems = (ids: string[]) => bulk('delete_items', ids);
export const undoDelete = (ids: string[]) => bulk('undo_delete', ids);
export const pinItems = (ids: string[], pinned: boolean) => bulk('pin_items', ids, { pinned });

export interface Collection { id: string; name: string; count: number }

function verifyCollections(result: unknown): { collections: Collection[]; itemIn: string[] } {
  const fail = () => { throw new Error('Collections could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, collections, itemIn } = result as Record<string, unknown>;
  const valid = Array.isArray(collections) && collections.length <= 1000 && collections.every((c) => typeof c === 'object' && c !== null
    && typeof (c as Collection).id === 'string' && ITEM_ID.test((c as Collection).id) && typeof (c as Collection).name === 'string' && count((c as Collection).count));
  if (protocolVersion !== 1 || !valid || !Array.isArray(itemIn) || !itemIn.every((id) => typeof id === 'string' && ITEM_ID.test(id))) return fail();
  return { collections: collections as Collection[], itemIn: itemIn as string[] };
}

export async function listCollections(item?: string) {
  return verifyCollections(await invoke<unknown>('collections', { request: { protocolVersion: 1, create: null, delete: null, item: item ?? null } }));
}
export async function createCollection(name: string) {
  return verifyCollections(await invoke<unknown>('collections', { request: { protocolVersion: 1, create: name, delete: null, item: null } }));
}
export async function deleteCollection(id: string) {
  return verifyCollections(await invoke<unknown>('collections', { request: { protocolVersion: 1, create: null, delete: id, item: null } }));
}
export async function setInCollection(collection: string, ids: string[], member: boolean): Promise<number> {
  const result = await invoke<unknown>('set_in_collection', { request: { protocolVersion: 1, collection, ids, member } });
  if (!count(result)) throw new Error('Collection change could not be verified.');
  return result as number;
}
