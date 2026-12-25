import React, { useState } from 'react';
import { useTranslation } from '@/hooks/useTranslation';
import { chooseLight, type Light, type LightMode } from '@/myshelf/light';
import { toast } from './actions';
import { errorText } from './api';
import { useAnswer } from './useAnswer';

/** The switch for Light mode in the library settings. */
export const LightSection: React.FC = () => {
  const _ = useTranslation();
  const { data } = useAnswer<Light>('light');
  const [chosen, setChosen] = useState<Light | null>(null);
  const light = chosen ?? data;
  if (!light) return null;
  return (
    <section className='mt-6'>
      <h3 className='text-sm font-semibold'>{_('Light mode')}</h3>
      <p className='text-base-content/70 mt-1 text-sm'>
        {_(
          'For a slow device: nothing moves on the screen, less memory is used, and new books are read one at a time.',
        )}
      </p>
      <label className='mt-3 flex items-center gap-3 text-sm'>
        <span className='sr-only'>{_('Light mode')}</span>
        <select
          value={light.mode}
          onChange={(event) =>
            chooseLight(event.target.value as LightMode).then(setChosen, (error) =>
              toast('error', errorText(error)),
            )
          }
          className='select select-sm eink-bordered border-base-300 bg-base-100 h-10 rounded-lg border text-sm'
        >
          <option value='auto'>
            {light.weak
              ? _('Automatic (on for this device)')
              : _('Automatic (off for this device)')}
          </option>
          <option value='on'>{_('Always on')}</option>
          <option value='off'>{_('Always off')}</option>
        </select>
      </label>
    </section>
  );
};
