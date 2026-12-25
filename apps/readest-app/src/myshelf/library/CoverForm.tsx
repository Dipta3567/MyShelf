import React, { useEffect, useRef, useState } from 'react';
import { useTranslation } from '@/hooks/useTranslation';
import { BUILTIN_COVER_SEARCH_ENGINES, getCoverSearchUrl } from '@/services/metadata/coverSearch';
import { openExternalUrl } from '@/utils/open';
import { toast } from './actions';
import type { Row } from './api';
import type { useFileActions } from './fileActions';
import { TextButton } from './parts';

const LONGEST_SIDE = 960;

/** The picture as base64, made smaller first. The library makes its own sizes from it. */
export const pictureText = async (picture: Blob): Promise<string> => {
  const bitmap = await createImageBitmap(picture);
  const scale = Math.min(1, LONGEST_SIDE / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(bitmap.width * scale));
  canvas.height = Math.max(1, Math.round(bitmap.height * scale));
  const context = canvas.getContext('2d');
  if (!context) throw new Error('No canvas');
  // A picture with transparent parts would become black.
  context.fillStyle = '#ffffff';
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  bitmap.close();
  return canvas.toDataURL('image/jpeg', 0.92).split(',')[1]!;
};

/** My own picture as the cover: from a file, or copied anywhere and pasted here. */
export const CoverForm: React.FC<{
  row: Row;
  actions: ReturnType<typeof useFileActions>;
  onDone: () => void;
}> = ({ row, actions, onDone }) => {
  const _ = useTranslation();
  const input = useRef<HTMLInputElement>(null);
  const [busy, setBusy] = useState(false);

  const save = async (picture: Blob | null) => {
    if (busy) return;
    setBusy(true);
    try {
      const text = picture ? await pictureText(picture) : null;
      const answer = await actions.run('set_cover', { content: row.content, picture: text });
      if (answer !== undefined) onDone();
    } catch (error) {
      console.warn('This picture cannot be used:', error);
      toast('error', _('This picture cannot be used as a cover'));
    } finally {
      setBusy(false);
    }
  };
  const latest = useRef(save);
  latest.current = save;

  useEffect(() => {
    const paste = (event: ClipboardEvent) => {
      const picture = [...(event.clipboardData?.files ?? [])].find((file) =>
        file.type.startsWith('image/'),
      );
      if (!picture) return;
      event.preventDefault();
      void latest.current(picture);
    };
    document.addEventListener('paste', paste);
    return () => document.removeEventListener('paste', paste);
  }, []);

  const search = BUILTIN_COVER_SEARCH_ENGINES[0]!;
  return (
    <div className='eink-bordered border-base-300 mt-3 flex flex-col gap-3 rounded-lg border p-3'>
      <p className='text-base-content/70 text-xs'>
        {_(
          'Choose a picture, or copy one anywhere and press Ctrl+V here. The book file is not changed.',
        )}
      </p>
      <input
        ref={input}
        type='file'
        accept='image/*'
        hidden
        onChange={(event) => {
          const picture = event.target.files?.[0];
          event.target.value = '';
          if (picture) void save(picture);
        }}
      />
      <div className='flex flex-wrap gap-2'>
        <TextButton tone='main' disabled={busy} onClick={() => input.current?.click()}>
          {_('Choose a picture…')}
        </TextButton>
        <TextButton
          title={_('Opens your browser with a search for the title and author')}
          onClick={() =>
            openExternalUrl(getCoverSearchUrl(search, `${row.title} ${row.author} book cover`))
          }
        >
          {_('Search with {{name}}', { name: search.name })}
        </TextButton>
        {row.own_cover > 0 && (
          <TextButton disabled={busy} onClick={() => void save(null)}>
            {_('Use the cover of the book again')}
          </TextButton>
        )}
      </div>
    </div>
  );
};
