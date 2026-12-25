/**
 * MyShelf stays offline unless the owner says otherwise. Every feature that
 * can reach the network has its own switch here, off by default, and "Offline
 * mode" turns all of them off at once. Settings are kept per device in
 * localStorage, because they must be readable before anything else has loaded.
 */
export const NETWORK_FEATURES = [
  'dictionaries',
  'onlineVoices',
  'speechServer',
  'onlineFonts',
  'catalogs',
  'readingSync',
] as const;
export type NetworkFeature = (typeof NETWORK_FEATURES)[number];

export interface NetworkPolicy {
  offline: boolean;
  allowed: Record<NetworkFeature, boolean>;
}

const STORAGE_KEY = 'myshelf.network';
export const NETWORK_POLICY_EVENT = 'myshelf-network-policy';

const closedPolicy = (): NetworkPolicy => ({
  offline: false,
  allowed: {
    dictionaries: false,
    onlineVoices: false,
    speechServer: false,
    onlineFonts: false,
    catalogs: false,
    readingSync: false,
  },
});

export const getNetworkPolicy = (): NetworkPolicy => {
  const policy = closedPolicy();
  try {
    const saved: unknown = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? 'null');
    if (typeof saved !== 'object' || saved === null) return policy;
    const { offline, allowed } = saved as { offline?: unknown; allowed?: Record<string, unknown> };
    policy.offline = offline === true;
    // Only a stored `true` opens a feature; anything unexpected keeps it shut.
    for (const feature of NETWORK_FEATURES) policy.allowed[feature] = allowed?.[feature] === true;
  } catch (error) {
    console.warn('Network settings could not be read, staying offline:', error);
    return closedPolicy();
  }
  return policy;
};

export const setNetworkPolicy = (policy: NetworkPolicy): void => {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(policy));
  window.dispatchEvent(new Event(NETWORK_POLICY_EVENT));
};

/** My switch for this feature, also while "Offline mode" closes everything for a time. */
export const isSwitchedOn = (feature: NetworkFeature): boolean =>
  getNetworkPolicy().allowed[feature];

export const isNetworkAllowed = (feature: NetworkFeature): boolean => {
  const policy = getNetworkPolicy();
  return !policy.offline && policy.allowed[feature];
};

export class NetworkBlockedError extends Error {
  constructor(readonly feature: NetworkFeature) {
    super(`MyShelf blocked a network request: "${feature}" is turned off in Settings`);
    this.name = 'NetworkBlockedError';
  }
}

export const requireNetwork = (feature: NetworkFeature): void => {
  if (!isNetworkAllowed(feature)) throw new NetworkBlockedError(feature);
};

/** True for addresses that never leave the app: its own files, blobs and IPC. */
export const isInternalUrl = (url: URL): boolean => {
  if (!['http:', 'https:', 'ws:', 'wss:'].includes(url.protocol)) return true;
  if (typeof window !== 'undefined' && url.origin === window.location.origin) return true;
  return url.hostname === 'localhost' ? false : /(^|\.)localhost$/.test(url.hostname);
};

const isHost = (hostname: string, domain: string) =>
  hostname === domain || hostname.endsWith(`.${domain}`);

/** Which switch an address belongs to. Unknown addresses need "catalogs". */
export const featureForUrl = (url: URL): NetworkFeature => {
  const host = url.hostname;
  if (isHost(host, 'wiktionary.org') || isHost(host, 'wikipedia.org')) return 'dictionaries';
  if (isHost(host, 'api.msedgeservices.com')) return 'onlineVoices';
  if (
    ['fonts.googleapis.com', 'fonts.gstatic.com', 'cdn.jsdelivr.net', 'cdnjs.cloudflare.com'].some(
      (domain) => isHost(host, domain),
    )
  ) {
    return 'onlineFonts';
  }
  return 'catalogs';
};

export const requireNetworkForUrl = (input: string | URL): void => {
  const url = new URL(input, typeof window === 'undefined' ? undefined : window.location.href);
  if (!isInternalUrl(url)) requireNetwork(featureForUrl(url));
};
