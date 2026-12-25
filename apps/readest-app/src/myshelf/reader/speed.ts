/** Speech speed is kept for each voice: one voice is clear at 2x, another only at 1x. */
type Speeds = { ttsRate?: number; ttsRates?: Record<string, number> };

export const speedOf = (settings: Speeds, voice: string): number =>
  settings.ttsRates?.[voice] ?? settings.ttsRate ?? 1;

export const withSpeed = (settings: Speeds, voice: string, rate: number) => ({
  ...settings.ttsRates,
  ...(voice ? { [voice]: rate } : {}),
});
