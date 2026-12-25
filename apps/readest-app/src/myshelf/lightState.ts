/** Whether Light mode is on in this window (see light.ts). The styles in globals.css ask the same mark. */
export const showLight = (on: boolean) => {
  document.documentElement.dataset['light'] = String(on);
};

export const isLight = () =>
  typeof document !== 'undefined' && document.documentElement.dataset['light'] === 'true';

/** Whether pages may move while turning. */
export const pagesMove = (settings: { animated?: boolean; isEink?: boolean }) =>
  !!settings.animated && !settings.isEink && !isLight();
