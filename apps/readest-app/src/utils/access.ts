import type { UserPlan } from '@/types/quota';

// MyShelf has no accounts, plans or payments.
//
// Features that run on the user's own device are always allowed, including the
// ones Readest sells. Features that need Readest's servers or a paid key are
// never allowed, and their buttons are removed as well.

type Gate = (plan?: UserPlan, customizationPurchased?: boolean) => boolean;

const allowed: Gate = () => true;
const removed: Gate = () => false;

export const isTTSCacheAllowed = allowed;
export const isAbsOfflineAllowed = allowed;
export const isAnkiAllowed = allowed;
export const isNearbyPairingAllowed = allowed;
export const isCustomizationAllowed = allowed;

export const isCloudSyncAllowed = removed;
export const isCloudSyncInPlan = removed;
export const isEmailInPlan = removed;
export const isTTSInPlan = removed;

export const isVoiceTierInPlan = (_tier: 'plus' | 'pro', _plan: UserPlan): boolean => false;
export const isCustomTranslatorAllowed = (_token: string | null | undefined): boolean => false;
export const isCustomTTSAllowed = isCustomTranslatorAllowed;

// Nobody is signed in, so there is never a token or a user id to send.
export const getAccessToken = async (): Promise<string | null> => null;
export const getSignedInToken = (): string | null => null;
export const getUserID = async (): Promise<string | null> => null;
export const getUserProfilePlan = (_token: string): UserPlan => 'free';
