import { useCallback, useEffect, useRef, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { getAllWindows } from '@tauri-apps/api/window';
import Dialog from '@/components/Dialog';
import QRCode from '@/components/settings/integrations/QRCode';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { useSettingsStore } from '@/store/settingsStore';
import { getNetworkPolicy } from '../network';
import SyncParts from './SyncParts';
import { getSyncChoice, incoming, outgoing } from './parts';
import { gather, goFurther, type Jump, readDeviceData, type SyncReport, takeIn } from './exchange';
import { readQrPicture, readSyncLink, type SyncLink, toSyncLink, useSyncScreen } from './link';

const FIELD =
  'input input-sm eink-bordered border-base-300 bg-base-100 h-9 w-full rounded-lg border px-2.5 text-sm';

type State =
  | { at: 'choose' }
  | { at: 'waiting'; link: SyncLink }
  | { at: 'typing' }
  | { at: 'busy' }
  | { at: 'done'; report: SyncReport }
  | { at: 'problem'; text: string };

/** The reader keeps a book's notes in memory and would write over the merged ones. */
const isReading = async () =>
  (await getAllWindows()).some((window) => window.label.startsWith('reader'));

/** Books where the newer place is far behind the other one. The app asks instead of guessing. */
export const Jumps = ({ jumps }: { jumps: Jump[] }) => {
  const _ = useTranslation();
  const { envConfig } = useEnv();
  const [chosen, setChosen] = useState<string[]>([]);
  const [problem, setProblem] = useState('');
  if (!jumps.length) return null;
  const percent = (part: number) => `${Math.round(part * 100)}%`;
  const choose = async (jump: Jump) => {
    try {
      const { settings } = useSettingsStore.getState();
      await goFurther(await envConfig.getAppService(), settings, jump);
      setChosen((list) => [...list, jump.book.hash]);
    } catch (error) {
      console.error('The place could not be changed:', error);
      setProblem(error instanceof Error ? error.message : String(error));
    }
  };
  return (
    <section className='flex flex-col gap-2'>
      <h3 className='font-semibold'>{_('Which place is right?')}</h3>
      <p className='text-base-content/70'>
        {_('Your newest place in these books is far behind an older one.')}
      </p>
      <ul className='flex flex-col gap-2'>
        {jumps.map((jump) => (
          <li
            key={jump.book.hash}
            className='eink-bordered border-base-300 flex items-center gap-3 rounded-lg border p-3'
          >
            <span className='min-w-0 flex-1'>
              <span className='line-clamp-2 font-medium'>{jump.book.title}</span>
              <span className='text-base-content/70' role='status'>
                {chosen.includes(jump.book.hash)
                  ? _('The place is now {{further}}', { further: percent(jump.further) })
                  : _('The place is now {{now}}, before it was {{further}}', {
                      now: percent(jump.now),
                      further: percent(jump.further),
                    })}
              </span>
            </span>
            {!chosen.includes(jump.book.hash) && (
              <button
                type='button'
                className='btn btn-outline btn-sm'
                onClick={() => void choose(jump)}
              >
                {_('Go to {{further}}', { further: percent(jump.further) })}
              </button>
            )}
          </li>
        ))}
      </ul>
      {problem && <p role='alert'>{problem}</p>}
    </section>
  );
};

/** Sync of progress and notes between two of my devices in the same Wi-Fi. */
const WifiSync = ({ first, onBusy }: { first: SyncLink | null; onBusy: (on: boolean) => void }) => {
  const _ = useTranslation();
  const { envConfig } = useEnv();
  const [state, setState] = useState<State>(first ? { at: 'typing' } : { at: 'choose' });
  const [address, setAddress] = useState(first?.addresses.join(', ') ?? '');
  const [code, setCode] = useState(first?.code ?? '');
  const photo = useRef<HTMLInputElement>(null);

  useEffect(() => onBusy(state.at === 'busy'), [state.at, onBusy]);

  const fail = useCallback((error: unknown) => {
    console.error('Wi-Fi sync:', error);
    setState({ at: 'problem', text: error instanceof Error ? error.message : String(error) });
  }, []);

  const check = async () => {
    if (getNetworkPolicy().offline) {
      throw new Error(_('Offline mode is on. Turn it off in Settings to sync.'));
    }
    if (await isReading()) throw new Error(_('Close the open books first, then sync.'));
  };

  // This device waits only while this part of the screen is open.
  const waiting = state.at === 'waiting';
  useEffect(() => {
    if (!waiting) return;
    const stop = listen('wifi-request', async () => {
      setState({ at: 'busy' });
      try {
        await check();
        const { settings } = useSettingsStore.getState();
        const theirs = readDeviceData(await invoke<string>('wifi_request'));
        const choice = getSyncChoice();
        const report = await takeIn(envConfig, settings, theirs, incoming(choice));
        const mine = await gather(await envConfig.getAppService(), settings, outgoing(choice));
        await invoke('wifi_answer', { good: true, data: JSON.stringify(mine) });
        setState({ at: 'done', report });
      } catch (error) {
        const data = error instanceof Error ? error.message : String(error);
        await invoke('wifi_answer', { good: false, data }).catch(console.error);
        fail(error);
      }
    });
    return () => {
      void stop.then((end) => end());
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [waiting]);
  useEffect(
    () => () => {
      invoke('wifi_close').catch((error) => console.error('Wi-Fi sync did not stop:', error));
    },
    [],
  );

  const wait = async () => {
    try {
      await check();
      const link = await invoke<SyncLink>('wifi_open');
      if (!link.addresses.length) throw new Error(_('This device is not in a Wi-Fi network.'));
      setState({ at: 'waiting', link });
    } catch (error) {
      fail(error);
    }
  };

  const connect = async () => {
    setState({ at: 'busy' });
    try {
      await check();
      const { settings } = useSettingsStore.getState();
      const choice = getSyncChoice();
      const mine = await gather(await envConfig.getAppService(), settings, outgoing(choice));
      const answer = await invoke<string>('wifi_call', {
        addresses: address
          .split(/[,\s]+/)
          .map((part) => part.trim())
          .filter(Boolean),
        code,
        data: JSON.stringify(mine),
      });
      const report = await takeIn(envConfig, settings, readDeviceData(answer), incoming(choice));
      setState({ at: 'done', report });
    } catch (error) {
      fail(error);
    }
  };

  const fill = (link: SyncLink | null) => {
    if (!link) return fail(_('No MyShelf code was found in this picture. Type the code instead.'));
    setAddress(link.addresses.join(', '));
    setCode(link.code);
  };

  if (state.at === 'busy') {
    return (
      <div role='status' className='flex flex-col items-center gap-3 py-10 text-sm'>
        <span className='loading loading-dots loading-md' />
        {_('The two devices are exchanging their changes…')}
      </div>
    );
  }
  if (state.at === 'problem' || state.at === 'done') {
    return (
      <div className='flex flex-col gap-4 py-3 text-sm'>
        {state.at === 'problem' ? (
          <p role='alert'>{_(state.text)}</p>
        ) : (
          <>
            <p className='font-semibold'>
              {getSyncChoice().direction === 'both'
                ? _('Both devices now know the same.')
                : _('The sync is finished.')}
            </p>
            <ul className='list-disc space-y-1 ps-5'>
              <li>{_('Books with changes: {{count}}', { count: state.report.changed })}</li>
              <li>
                {_('Books with a new place, bookmark or note: {{count}}', {
                  count: state.report.notes,
                })}
              </li>
              {state.report.words > 0 && (
                <li>{_('New words: {{count}}', { count: state.report.words })}</li>
              )}
              {state.report.fonts > 0 && (
                <li>{_('New fonts: {{count}}', { count: state.report.fonts })}</li>
              )}
              {state.report.settings && (
                <li>{_('The page settings of the other device are used now.')}</li>
              )}
              {state.report.waiting > 0 && (
                <li>
                  {_('Books that are only on the other device: {{count}}. Their notes are kept.', {
                    count: state.report.waiting,
                  })}
                </li>
              )}
            </ul>
            <Jumps jumps={state.report.jumps} />
          </>
        )}
        <button
          type='button'
          className='btn btn-outline'
          onClick={() => setState({ at: first ? 'typing' : 'choose' })}
        >
          {state.at === 'problem' ? _('Try Again') : _('Sync another device')}
        </button>
      </div>
    );
  }
  if (state.at === 'waiting') {
    const { link } = state;
    return (
      <div className='flex flex-col gap-4 py-2 text-sm'>
        <p>{_('On the other device: Settings menu > Wi-Fi Sync > Connect. Then scan this.')}</p>
        <QRCode value={toSyncLink(link)} />
        <dl className='grid grid-cols-[auto_1fr] gap-x-3 gap-y-1'>
          <dt className='text-base-content/70'>{_('Address')}</dt>
          <dd className='select-text font-mono'>{link.addresses[0]}</dd>
          <dt className='text-base-content/70'>{_('Code')}</dt>
          <dd className='select-text font-mono'>{link.code}</dd>
        </dl>
        <p className='text-base-content/70'>
          {_('This device waits only while this window is open. The code is new each time.')}
        </p>
      </div>
    );
  }
  if (state.at === 'typing') {
    return (
      <form
        className='flex flex-col gap-4 py-2 text-sm'
        onSubmit={(event) => {
          event.preventDefault();
          void connect();
        }}
      >
        <p>{_('Connect only to your own device.')}</p>
        <button type='button' className='btn btn-outline' onClick={() => photo.current?.click()}>
          {_('Take a photo of the QR code')}
        </button>
        <input
          ref={photo}
          type='file'
          accept='image/*'
          capture='environment'
          className='hidden'
          aria-label={_('Take a photo of the QR code')}
          onChange={async (event) => {
            const file = event.target.files?.[0];
            event.target.value = '';
            if (!file) return;
            try {
              fill(readSyncLink((await readQrPicture(file)) ?? ''));
            } catch (error) {
              fail(error);
            }
          }}
        />
        <label className='flex flex-col gap-1'>
          {_('Address')}
          <input
            className={FIELD}
            value={address}
            placeholder='192.168.1.5:50123'
            spellCheck={false}
            onChange={(event) => setAddress(event.target.value)}
          />
        </label>
        <label className='flex flex-col gap-1'>
          {_('Code')}
          <input
            className={FIELD}
            value={code}
            placeholder='XXXXX-XXXXX-XXXXX-XXXXX'
            spellCheck={false}
            autoCapitalize='characters'
            onChange={(event) => setCode(event.target.value)}
          />
        </label>
        <button
          type='submit'
          className='btn btn-contrast'
          disabled={!address.trim() || !code.trim()}
        >
          {_('Connect')}
        </button>
      </form>
    );
  }
  return (
    <div className='flex flex-col gap-4 py-2 text-sm'>
      <p>
        {_(
          'Connects two of your devices in the same Wi-Fi, encrypted and without a server. Book files are not sent.',
        )}
      </p>
      <SyncParts />
      <button type='button' className='btn btn-outline' onClick={wait}>
        {_('Show a code on this device')}
      </button>
      <button type='button' className='btn btn-outline' onClick={() => setState({ at: 'typing' })}>
        {_('Connect to the other device')}
      </button>
      <p className='text-base-content/70'>
        {_(
          'Easiest: show the code on the phone and connect from the PC. Otherwise Windows may ask if MyShelf may use the network.',
        )}
      </p>
    </div>
  );
};

const WifiSyncDialog = () => {
  const _ = useTranslation();
  const { open, link } = useSyncScreen();
  const [busy, setBusy] = useState(false);
  if (!open) return null;
  return (
    <Dialog
      isOpen
      title={_('Wi-Fi Sync')}
      dismissible={!busy}
      onClose={() => {
        if (!busy) useSyncScreen.setState({ open: false, link: null });
      }}
      boxClassName='sm:max-w-[480px] sm:h-fit! sm:max-h-[90vh]'
      contentClassName='px-5! pb-5'
    >
      <WifiSync key={link?.code ?? ''} first={link} onBusy={setBusy} />
    </Dialog>
  );
};

export default WifiSyncDialog;
