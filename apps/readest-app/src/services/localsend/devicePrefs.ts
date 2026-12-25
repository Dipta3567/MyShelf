// Per-device LocalSend preferences, stored in localStorage (not synced
// across devices): each device opts into being a LocalSend peer on its own.

import { getNetworkPolicy } from '@/myshelf/network';

const ENABLED_KEY = 'readest-localsend-enabled';
const ALIAS_KEY = 'readest-localsend-alias';

/**
 * Whether this device runs the LocalSend service. Off until the user turns it
 * on: starting it opens a listener on the local network.
 */
export function isLocalSendEnabled(): boolean {
  try {
    return localStorage.getItem(ENABLED_KEY) === 'true' && !getNetworkPolicy().offline;
  } catch {
    return false;
  }
}

export function setLocalSendEnabled(enabled: boolean): void {
  try {
    localStorage.setItem(ENABLED_KEY, enabled ? 'true' : 'false');
  } catch {
    /* localStorage unavailable — the default (off) stands */
  }
}

/** The device alias announced to peers. Empty string means "use the default". */
export function getLocalSendAlias(): string {
  try {
    return localStorage.getItem(ALIAS_KEY) ?? '';
  } catch {
    return '';
  }
}

export function setLocalSendAlias(alias: string): void {
  try {
    localStorage.setItem(ALIAS_KEY, alias);
  } catch {
    /* localStorage unavailable — default alias stands */
  }
}
