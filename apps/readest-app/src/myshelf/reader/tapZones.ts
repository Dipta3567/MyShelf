/** What a tap on one part of the page does. */
export const TAP_ACTIONS = ['previous', 'next', 'menu', 'none'] as const;
export type TapAction = (typeof TAP_ACTIONS)[number];

/** Nine parts: three rows of three, from the top left to the bottom right. */
export type TapZones = TapAction[];

/** The start for own zones: the same as without them. */
export const USUAL_ZONES: TapZones = [
  'previous',
  'menu',
  'next',
  'previous',
  'menu',
  'next',
  'previous',
  'menu',
  'next',
];

/** Without a part for the menu there would be no way back to the settings. */
export const isUsable = (zones?: TapZones | null): zones is TapZones =>
  zones?.length === 9 && zones.includes('menu');

const third = (part: number) => Math.min(2, Math.max(0, Math.floor(part * 3)));

/** `x` and `y`: how far across and down the page, from 0 to 1. */
export const tapAction = (zones: TapZones, x: number, y: number): TapAction =>
  zones[third(y) * 3 + third(x)]!;
