import { useState } from 'react';
import { useTranslation } from '@/hooks/useTranslation';
import { stubTranslation as stub } from '@/utils/misc';
import { type Direction, getSyncChoice, PARTS, type Part, setSyncChoice } from './parts';

const NAMES: Record<Part, string> = {
  progress: stub('Reading places and chapters read'),
  notes: stub('Bookmarks, highlights and notes'),
  library: stub('Ratings, reviews, tags and shelves'),
  statistics: stub('Reading statistics'),
  words: stub('Saved words'),
  fonts: stub('My own fonts'),
  settings: stub('Page settings (only with "Only receive")'),
};
const DIRECTIONS: [Direction, string][] = [
  ['both', stub('Send and receive')],
  ['send', stub('Only send')],
  ['receive', stub('Only receive')],
];

/** What this device sends and takes. The other device makes its own choice. */
const SyncParts = () => {
  const _ = useTranslation();
  const [choice, setChoice] = useState(getSyncChoice);
  const change = (patch: Partial<typeof choice>) => {
    const next = { ...choice, ...patch };
    setSyncChoice(next);
    setChoice(next);
  };
  return (
    <details className='eink-bordered border-base-300 rounded-lg border px-3 py-2'>
      <summary className='cursor-pointer'>{_('What this device syncs')}</summary>
      <fieldset className='mt-2 flex flex-wrap gap-x-4 gap-y-1'>
        <legend className='sr-only'>{_('Direction')}</legend>
        {DIRECTIONS.map(([direction, label]) => (
          <label key={direction} className='flex items-center gap-2 py-1'>
            <input
              type='radio'
              name='sync-direction'
              className='radio radio-sm'
              checked={choice.direction === direction}
              onChange={() => change({ direction })}
            />
            {_(label)}
          </label>
        ))}
      </fieldset>
      <ul className='mt-1'>
        {PARTS.map((part) => (
          <li key={part}>
            <label className='flex items-center gap-2 py-1'>
              <input
                type='checkbox'
                className='checkbox checkbox-sm'
                checked={choice.parts.includes(part)}
                onChange={(event) =>
                  change({
                    parts: PARTS.filter((p) =>
                      p === part ? event.target.checked : choice.parts.includes(p),
                    ),
                  })
                }
              />
              {_(NAMES[part])}
            </label>
          </li>
        ))}
      </ul>
    </details>
  );
};

export default SyncParts;
