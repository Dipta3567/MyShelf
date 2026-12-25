import clsx from 'clsx';
import { BoxedList, SettingsSwitchRow } from '@/components/settings/primitives';
import { useTranslation } from '@/hooks/useTranslation';
import { stubTranslation as stub } from '@/utils/misc';
import { isUsable, TAP_ACTIONS, type TapAction, type TapZones, USUAL_ZONES } from './tapZones';

const NAMES: Record<TapAction, string> = {
  previous: stub('Previous Page'),
  next: stub('Next Page'),
  menu: stub('Menu'),
  none: stub('Nothing'),
};
const PLACES = [
  stub('Top left'),
  stub('Top middle'),
  stub('Top right'),
  stub('Middle left'),
  stub('Center'),
  stub('Middle right'),
  stub('Bottom left'),
  stub('Bottom middle'),
  stub('Bottom right'),
];

type Props = {
  zones: TapZones | null;
  disabled?: boolean;
  onChange: (zones: TapZones | null) => void;
};

/** Settings > Control: choose what a tap does in each of nine parts of the page. */
const TapZonesRow = ({ zones, disabled, onChange }: Props) => {
  const _ = useTranslation();
  const next = (index: number) => {
    if (!zones) return;
    const now = TAP_ACTIONS.indexOf(zones[index]!);
    for (let step = 1; step < TAP_ACTIONS.length; step++) {
      const changed = [...zones];
      changed[index] = TAP_ACTIONS[(now + step) % TAP_ACTIONS.length]!;
      // The last part that opens the menu keeps it.
      if (isUsable(changed)) return onChange(changed);
    }
  };
  return (
    <BoxedList title={_('Tap Zones')} data-setting-id='settings.control.tapZones'>
      <SettingsSwitchRow
        label={_('Own Tap Zones')}
        checked={!!zones}
        disabled={disabled}
        onChange={() => onChange(zones ? null : [...USUAL_ZONES])}
      />
      {zones && !disabled && (
        <div className='flex flex-col gap-2 p-4'>
          <p className='text-base-content/70 text-sm'>
            {_('Press a part to change what a tap there does. One part always opens the menu.')}
          </p>
          <div className='grid grid-cols-3 gap-1' dir='ltr'>
            {zones.map((action, index) => (
              <button
                key={PLACES[index]}
                type='button'
                onClick={() => next(index)}
                aria-label={`${_(PLACES[index]!)}: ${_(NAMES[action])}`}
                className={clsx(
                  'eink-bordered min-h-16 rounded-lg px-1 text-sm',
                  action === 'menu' ? 'bg-base-300 font-semibold' : 'bg-base-200',
                  action === 'none' && 'text-base-content/50',
                )}
              >
                {_(NAMES[action])}
              </button>
            ))}
          </div>
        </div>
      )}
    </BoxedList>
  );
};

export default TapZonesRow;
