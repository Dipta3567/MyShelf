import React, { useState } from 'react';
import { MdClose } from 'react-icons/md';
import Dialog from '@/components/Dialog';
import { stubTranslation as stub } from '@/utils/misc';
import { useTranslation } from '@/hooks/useTranslation';
import type { Rule } from './api';
import { QUALITIES, STATUSES } from './labels';
import { TextButton } from './parts';
import { useLibraryScreen } from './store';

type Kind = 'text' | 'number' | 'date' | 'yes' | [string, string][];

const HEALTHS: [string, string][] = [
  ['ok', stub('Good')],
  ['damaged', stub('Damaged')],
  ['protected', stub('Copy-protected')],
  ['password', stub('Needs a password')],
  ['unreadable', stub('Cannot be read')],
];
const STATES: [string, string][] = [
  ['present', stub('On this device or drive')],
  ['away', stub('Drive not connected')],
  ['deleted', stub('Deleted')],
];
const BADGES: [string, string][] = [
  ['new', stub('New')],
  ['updated', stub('Updated')],
];

/** Fields that the library can filter by; see `field` in query.rs. */
export const FIELDS: [key: string, label: string, kind: Kind][] = [
  ['title', stub('Title'), 'text'],
  ['author', stub('Author'), 'text'],
  ['series', stub('Series'), 'text'],
  ['volume', stub('Volume'), 'text'],
  ['format', stub('Format'), 'text'],
  ['language', stub('Language'), 'text'],
  ['folder', stub('Folder'), 'text'],
  ['file', stub('File name'), 'text'],
  ['publisher', stub('Publisher'), 'text'],
  ['published', stub('Published'), 'text'],
  ['tag', stub('Tag'), 'text'],
  ['collection', stub('Collection'), 'text'],
  ['group', stub('My group'), 'text'],
  ['subject', stub('Subject'), 'text'],
  ['column', stub('My columns'), 'text'],
  ['status', stub('Reading status'), STATUSES],
  ['quality', stub('Translation'), QUALITIES],
  ['health', stub('Condition'), HEALTHS],
  ['state', stub('Where the file is'), STATES],
  ['badge', stub('New or updated'), BADGES],
  ['size', stub('File size in MB'), 'number'],
  ['chapters', stub('Number of chapters'), 'number'],
  ['pages', stub('Number of pages'), 'number'],
  ['words', stub('Number of words'), 'number'],
  ['images', stub('Number of pictures'), 'number'],
  ['progress', stub('Progress in %'), 'number'],
  ['rating', stub('My rating (0 to 10)'), 'number'],
  ['copies', stub('Number of copies'), 'number'],
  ['added', stub('Date added'), 'date'],
  ['opened', stub('Last read'), 'date'],
  ['deleted', stub('Date deleted'), 'date'],
  ['favourite', stub('Favourite'), 'yes'],
  ['scanned', stub('Scanned pages'), 'yes'],
  ['video', stub('With video'), 'yes'],
  ['audio', stub('With audio'), 'yes'],
];

const OPS: Record<'text' | 'number' | 'date' | 'choice', [string, string][]> = {
  text: [
    ['contains', stub('contains')],
    ['lacks', stub('does not contain')],
    ['is', stub('is')],
    ['not', stub('is not')],
    ['pattern', stub('fits the pattern (RegEx)')],
  ],
  number: [
    ['more', stub('is at least')],
    ['less', stub('is at most')],
    ['is', stub('is')],
    ['not', stub('is not')],
  ],
  date: [
    ['within', stub('in the last … days')],
    ['before', stub('more than … days ago')],
  ],
  choice: [
    ['is', stub('is')],
    ['not', stub('is not')],
  ],
};

export const kindOf = (field: string): Kind => FIELDS.find(([key]) => key === field)?.[2] ?? 'text';

const opsOf = (kind: Kind) =>
  kind === 'yes' ? null : Array.isArray(kind) ? OPS.choice : OPS[kind as 'text'];

/** A new rule for a field, with values that the library accepts. */
export const freshRule = (field: string): Rule => {
  const kind = kindOf(field);
  if (kind === 'yes') return { field, op: 'is', value: 1 };
  if (Array.isArray(kind)) return { field, op: 'is', value: kind[0]![0] };
  return { field, op: OPS[kind][0]![0], value: kind === 'text' ? '' : kind === 'date' ? 7 : 1 };
};

const SELECT =
  'select select-sm eink-bordered border-base-300 bg-base-100 h-9 min-w-0 rounded-lg border text-sm';

const RuleLine: React.FC<{
  rule: Rule;
  onChange: (rule: Rule) => void;
  onRemove: () => void;
}> = ({ rule, onChange, onRemove }) => {
  const _ = useTranslation();
  const kind = kindOf(rule.field);
  const ops = opsOf(kind);
  return (
    <li className='flex flex-wrap items-center gap-2 py-2'>
      <select
        aria-label={_('Field')}
        className={SELECT}
        value={rule.field}
        onChange={(event) => onChange(freshRule(event.target.value))}
      >
        {FIELDS.map(([key, label]) => (
          <option key={key} value={key}>
            {_(label)}
          </option>
        ))}
      </select>
      {ops ? (
        <select
          aria-label={_('Comparison')}
          className={SELECT}
          value={rule.op}
          onChange={(event) => onChange({ ...rule, op: event.target.value })}
        >
          {ops.map(([key, label]) => (
            <option key={key} value={key}>
              {_(label)}
            </option>
          ))}
        </select>
      ) : (
        <select
          aria-label={_('Value')}
          className={SELECT}
          value={Number(rule.value) ? 1 : 0}
          onChange={(event) => onChange({ ...rule, value: Number(event.target.value) })}
        >
          <option value={1}>{_('yes')}</option>
          <option value={0}>{_('no')}</option>
        </select>
      )}
      {Array.isArray(kind) ? (
        <select
          aria-label={_('Value')}
          className={SELECT}
          value={String(rule.value ?? '')}
          onChange={(event) => onChange({ ...rule, value: event.target.value })}
        >
          {kind.map(([key, label]) => (
            <option key={key} value={key}>
              {_(label)}
            </option>
          ))}
        </select>
      ) : kind === 'yes' ? null : (
        <input
          aria-label={_('Value')}
          type={kind === 'text' ? 'text' : 'number'}
          min={0}
          step='any'
          value={String(rule.value ?? '')}
          onChange={(event) =>
            onChange({
              ...rule,
              value: kind === 'text' ? event.target.value : Number(event.target.value),
            })
          }
          className='input input-sm eink-bordered border-base-300 bg-base-100 h-9 min-w-24 flex-1 rounded-lg border px-2.5 text-sm'
        />
      )}
      <button
        type='button'
        aria-label={_('Remove this filter')}
        className='touch-target hover:bg-base-200 flex h-8 w-8 items-center justify-center rounded-full'
        onClick={onRemove}
      >
        <MdClose size={18} />
      </button>
    </li>
  );
};

export const FiltersDialog: React.FC<{ onClose: () => void }> = ({ onClose }) => {
  const _ = useTranslation();
  const view = useLibraryScreen((s) => s.view);
  const setView = useLibraryScreen((s) => s.setView);
  const [rules, setRules] = useState<Rule[]>(view.rules.length ? view.rules : [freshRule('title')]);
  const [any, setAny] = useState(view.any);
  const use = (list: Rule[]) => {
    // An empty text would hide nothing or everything, so it is not a filter.
    const ready = list.filter((r) => !(kindOf(r.field) === 'text' && !String(r.value).trim()));
    setView({ rules: ready, any });
    onClose();
  };
  return (
    <Dialog
      isOpen
      title={_('Filters')}
      onClose={onClose}
      aboveKeyboard
      boxClassName='sm:max-w-[680px] sm:h-fit!'
      contentClassName='px-5! pb-5'
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          use(rules);
        }}
      >
        <label className='flex items-center gap-2 text-sm'>
          {_('Show files that fit')}
          <select
            className={SELECT}
            value={any ? 'any' : 'all'}
            onChange={(event) => setAny(event.target.value === 'any')}
          >
            <option value='all'>{_('all filters')}</option>
            <option value='any'>{_('at least one filter')}</option>
          </select>
        </label>
        <ul className='divide-base-200 my-2 divide-y'>
          {rules.map((rule, index) => (
            <RuleLine
              key={index}
              rule={rule}
              onChange={(next) => setRules(rules.map((r, i) => (i === index ? next : r)))}
              onRemove={() => setRules(rules.filter((_r, i) => i !== index))}
            />
          ))}
        </ul>
        <div className='flex flex-wrap justify-between gap-2'>
          <TextButton
            disabled={rules.length >= 30}
            onClick={() => setRules([...rules, freshRule('title')])}
          >
            {_('Add a filter')}
          </TextButton>
          <span className='flex gap-2'>
            <TextButton onClick={() => use([])}>{_('Show everything')}</TextButton>
            <TextButton type='submit' tone='main'>
              {_('Use filters')}
            </TextButton>
          </span>
        </div>
      </form>
    </Dialog>
  );
};
