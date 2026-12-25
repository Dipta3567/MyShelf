import React, { useEffect, useRef, useState } from 'react';
import { MdOutlineSaveAlt } from 'react-icons/md';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import type { TTSController } from '@/services/tts/TTSController';
import { useBookDataStore } from '@/store/bookDataStore';
import { eventDispatcher } from '@/utils/event';
import { makeSafeFilename } from '@/utils/misc';
import { makeSoundFile } from './saveAudio';

/** Saves the chapter that is being read aloud. Only voices of the system can do this. */
export const SaveAudioButton: React.FC<{
  bookKey: string;
  section: number | null;
  getController: () => TTSController | null;
}> = ({ bookKey, section, getController }) => {
  const _ = useTranslation();
  const { envConfig } = useEnv();
  const [state, setState] = useState<{ done: number; total: number } | null>(null);
  const stop = useRef<AbortController | null>(null);
  useEffect(() => () => stop.current?.abort(), []);
  const controller = getController();
  if (section === null || !controller?.canSaveAudio()) return null;

  const save = async () => {
    const mine = new AbortController();
    stop.current = mine;
    setState({ done: 0, total: 0 });
    const say = (type: string, message: string) =>
      eventDispatcher.dispatch('toast', { type, message, timeout: 5000 });
    try {
      const sentences = await controller.listSentences(section);
      if (!sentences?.length) {
        say('info', _('There is no text to read in this chapter.'));
        return;
      }
      const file = await makeSoundFile(
        sentences,
        ({ lang, text }) => controller.makeSound(lang, text),
        (done, total) => !mine.signal.aborted && setState({ done, total }),
        mine.signal,
      );
      if (!file || mine.signal.aborted) return;
      const title = useBookDataStore.getState().getBookData(bookKey)?.book?.title ?? 'MyShelf';
      const chapter = controller.view.lastLocation?.tocItem?.label?.trim() || String(section + 1);
      const name = `${makeSafeFilename(`${title} - ${chapter}`)}.${file.extension}`;
      const service = await envConfig.getAppService();
      const bytes = await new Blob(file.parts).arrayBuffer();
      const saved = await service.saveFile(name, bytes, { mimeType: file.mimeType });
      if (saved) say('success', _('The chapter is saved as a sound file.'));
    } catch (error) {
      console.error('The chapter could not be saved as sound:', error);
      say('error', _('The chapter could not be saved as a sound file.'));
    } finally {
      stop.current = null;
      setState(null);
    }
  };

  return (
    <button
      type='button'
      onClick={() => (state ? stop.current?.abort() : void save())}
      className='not-eink:bg-base-200 eink-bordered flex w-full items-center gap-3 rounded-xl px-3 py-2.5'
    >
      <MdOutlineSaveAlt size={24} className='shrink-0' aria-hidden='true' />
      <span className='flex min-w-0 flex-1 flex-col items-start'>
        <span className='text-sm font-semibold'>
          {state ? _('Stop saving') : _('Save this chapter as a sound file…')}
        </span>
        {state && (
          <span role='status' className='text-base-content/60 text-xs tabular-nums'>
            {_('Sentence {{done}} of {{total}}', state)}
          </span>
        )}
      </span>
    </button>
  );
};
