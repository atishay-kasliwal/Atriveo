import { invoke, isTauri } from '@tauri-apps/api/core';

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
