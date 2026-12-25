// @vitest-environment happy-dom
import { describe, it, expect, vi, afterEach } from 'vitest';
import { render, cleanup, screen, fireEvent, within } from '@testing-library/react';
import { invoke } from '@tauri-apps/api/core';

vi.mock('@tauri-apps/api/core', () => ({ invoke: vi.fn() }));
const platform = vi.hoisted(() => ({
  isWindowsApp: false,
  isMobileApp: false,
  hasOrientationLock: false,
}));

/**
 * Settings > Behavior > Device: Gamepad Support (issue #5979), Hide Bookshelf
 * Buttons and Orientation.
 *
 * Gamepad Support (issue #5979).
 *
 * The reader polls the Web Gamepad API and replays every button as a
 * synthetic key event. On a Steam Deck that fights Steam Input, which is
 * already mapping the same physical buttons to keys, so every press lands
 * twice. There was no way to turn the built-in support off.
 */

const sysSettings: Record<string, unknown> = { gamepadEnabled: true };
const view = { bookEink: false, globalEink: false };

vi.mock('@/context/EnvContext', () => ({
  useEnv: () => ({ envConfig: {}, appService: { ...platform } }),
}));

vi.mock('@/hooks/useTranslation', () => ({
  useTranslation: () => (s: string) => s,
}));

vi.mock('@/store/readerStore', () => ({
  useReaderStore: () => ({
    getView: () => null,
    getViews: () => [],
    getViewSettings: () => ({
      scrolled: false,
      noContinuousScroll: false,
      isEink: view.bookEink,
      screenOrientation: 'auto',
    }),
    recreateViewer: vi.fn(),
  }),
}));

vi.mock('@/store/bookDataStore', () => ({
  useBookDataStore: () => ({
    getBookData: () => ({ isFixedLayout: false, book: { format: 'EPUB' } }),
  }),
}));

vi.mock('@/store/settingsStore', () => ({
  useSettingsStore: () => ({
    settings: { globalViewSettings: { isEink: view.globalEink }, ...sysSettings },
  }),
}));

vi.mock('@/hooks/useResetSettings', () => ({
  useResetViewSettings: () => vi.fn(),
}));

vi.mock('@/hooks/useEinkMode', () => ({
  useEinkMode: () => ({ applyEinkMode: vi.fn() }),
}));

const saveSysSettings = vi.fn();
const saveViewSettings = vi.fn();
vi.mock('@/helpers/settings', () => ({
  saveViewSettings: (...args: unknown[]) => saveViewSettings(...args),
  saveSysSettings: (...args: unknown[]) => saveSysSettings(...args),
}));

const lockScreenOrientation = vi.fn();
vi.mock('@/utils/bridge', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/utils/bridge')>()),
  lockScreenOrientation: (...args: unknown[]) => lockScreenOrientation(...args),
}));

vi.mock('@/services/environment', () => ({
  isTauriAppPlatform: () => false,
}));

vi.mock('@/utils/share', () => ({
  canShareText: () => true,
}));

vi.mock('@/utils/telemetry', () => ({
  optInTelemetry: vi.fn(),
  optOutTelemetry: vi.fn(),
}));

// Unrelated to the Device section and pulls in the device-control store.
vi.mock('@/components/settings/PageTurnerSettings', () => ({
  default: () => null,
}));

vi.mock('@/utils/style', () => ({ getStyles: () => '' }));
vi.mock('@/utils/config', async (importOriginal) => ({
  ...(await importOriginal<typeof import('@/utils/config')>()),
  getMaxInlineSize: () => 720,
}));
vi.mock('@/app/reader/hooks/useCapturedTurn', () => ({
  applyPageTurnAttributes: vi.fn(),
}));

import ControlPanel from '@/components/settings/ControlPanel';
import { DEFAULT_SYSTEM_SETTINGS } from '@/services/constants';

const gamepadSwitch = () =>
  screen
    .getByText('Gamepad Support')
    .closest('[data-setting-id="settings.control.gamepadEnabled"]')
    ?.querySelector('input') as HTMLInputElement | null;

afterEach(() => {
  cleanup();
  saveSysSettings.mockClear();
  saveViewSettings.mockClear();
  lockScreenOrientation.mockClear();
  sysSettings['gamepadEnabled'] = true;
  view.bookEink = false;
  view.globalEink = false;
  platform.isWindowsApp = false;
  platform.isMobileApp = false;
  platform.hasOrientationLock = false;
  vi.mocked(invoke).mockReset();
});

describe('Windows Explorer thumbnails', () => {
  it('has no switch, because MyShelf puts nothing into the Explorer', () => {
    platform.isWindowsApp = true;
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);
    expect(document.body.textContent).not.toContain('File Explorer');
    expect(invoke).not.toHaveBeenCalled();
  });
});

describe('Settings > Behavior > Device > Gamepad Support', () => {
  it('reflects the saved gamepad preference', () => {
    sysSettings['gamepadEnabled'] = false;
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);

    expect(gamepadSwitch()?.checked).toBe(false);
  });

  it('persists the gamepad preference when toggled off', () => {
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);
    expect(gamepadSwitch()?.checked).toBe(true);

    fireEvent.click(gamepadSwitch()!);

    expect(saveSysSettings).toHaveBeenCalledWith({}, 'gamepadEnabled', false);
  });
});

const hideButtonsSwitch = () =>
  screen
    .getByText('Hide Bookshelf Buttons')
    .closest('[data-setting-id="settings.control.hideBookshelfPageButtons"]')
    ?.querySelector('input') as HTMLInputElement | null;

describe('Settings > Behavior > Device > Hide Bookshelf Buttons', () => {
  it('is on by default', () => {
    expect(DEFAULT_SYSTEM_SETTINGS.hideBookshelfPageButtons).toBe(true);
  });

  // The library shows its e-ink buttons from the global E-Ink setting, so a
  // book with its own E-Ink value must not gate the switch.
  it('is enabled when the library is in e-ink mode but the book is not', () => {
    view.globalEink = true;
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);

    expect(hideButtonsSwitch()?.disabled).toBe(false);
  });

  it('is disabled when only the book is in e-ink mode', () => {
    view.bookEink = true;
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);

    expect(hideButtonsSwitch()?.disabled).toBe(true);
  });
});

describe('Settings > Behavior > Device > Orientation', () => {
  it('is hidden where the app cannot lock the orientation', () => {
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);

    expect(screen.queryByText('Orientation')).toBeNull();
  });

  it('sits in the Device section and locks the chosen orientation', () => {
    platform.isMobileApp = true;
    platform.hasOrientationLock = true;
    render(<ControlPanel bookKey='test' onRegisterReset={() => {}} />);

    const device = document.querySelector<HTMLElement>(
      '[data-setting-id="settings.control.device"]',
    )!;
    expect(within(device).queryByText('Orientation')).not.toBeNull();

    fireEvent.click(device.querySelector('[data-tip="Landscape"] button')!);

    expect(saveViewSettings).toHaveBeenLastCalledWith(
      {},
      'test',
      'screenOrientation',
      'landscape',
      false,
      false,
    );
    expect(lockScreenOrientation).toHaveBeenLastCalledWith({ orientation: 'landscape' });
  });
});
