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
}

/** Content-free storage state reported by the core. `browser` means no native store. */
export type SettingsStorage = 'saved' | 'firstRun' | 'recovered' | 'unavailable' | 'browser';

export interface SettingsResult {
  settings: WorkspaceSettings;
  storage: SettingsStorage;
}

const STORAGE_STATES: readonly string[] = ['saved', 'firstRun', 'recovered', 'unavailable'];

function verifySettings(result: unknown): SettingsResult {
  const fail = () => { throw new Error('Workspace settings could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, settings, storage } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof storage !== 'string' || !STORAGE_STATES.includes(storage)) return fail();
  if (typeof settings !== 'object' || settings === null) return fail();
  const { appearance, expandedCategories, keepRunningInBackground } = settings as Record<string, unknown>;
  if (!['system', 'light', 'dark'].includes(appearance as string)) return fail();
  if (typeof keepRunningInBackground !== 'boolean') return fail();
  if (!Array.isArray(expandedCategories) || expandedCategories.length === 0 || expandedCategories.length > CATEGORY_IDS.length) return fail();
  const categories = expandedCategories as unknown[];
  if (!categories.every((id, index) => (CATEGORY_IDS as readonly unknown[]).includes(id) && categories.indexOf(id) === index)) return fail();
  return {
    settings: { appearance: appearance as Appearance, expandedCategories: categories as CategoryId[], keepRunningInBackground },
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
}

const HEALTH: readonly string[] = ['ready', 'created', 'keysMissing', 'damaged', 'newerVersion', 'keystoreUnavailable', 'unavailable'];

function verifyHistory(result: unknown): HistoryStatus {
  const fail = () => { throw new Error('History status could not be verified.'); };
  if (typeof result !== 'object' || result === null) return fail();
  const { protocolVersion, health, encrypted, itemCount } = result as Record<string, unknown>;
  if (protocolVersion !== 1 || typeof health !== 'string' || !HEALTH.includes(health) || encrypted !== true) return fail();
  if (itemCount !== null && !(typeof itemCount === 'number' && Number.isSafeInteger(itemCount) && itemCount >= 0)) return fail();
  return { health: health as HistoryHealth, encrypted: true, itemCount: itemCount as number | null };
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
