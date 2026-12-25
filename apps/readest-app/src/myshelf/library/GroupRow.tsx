import React from 'react';
import type { Group, Page, Row, View } from './api';
import { Cover } from './parts';
import { useLibraryScreen } from './store';
import { useAnswer } from './useAnswer';

const SHOWN = 20;

/** The first books of a group as a row of covers that scrolls sideways. */
export const GroupRow: React.FC<{
  group: Group;
  onOpen: (row: Row) => void;
  onMenu: (row: Row, at: { x: number; y: number }) => void;
  onAll: () => void;
  allLabel: string;
}> = ({ group, onOpen, onMenu, onAll, allLabel }) => {
  const view = useLibraryScreen((s) => s.view);
  const inside: View = { ...view, path: [...view.path, group.key] };
  const { data } = useAnswer<Page<Row>>('rows', { view: inside, offset: 0, limit: SHOWN });
  return (
    <ul className='flex h-[172px] gap-3 overflow-x-auto px-4 pb-3'>
      {(data?.rows ?? []).map((row) => (
        <li key={row.file} className='w-[108px] shrink-0'>
          <button
            type='button'
            data-file={row.file}
            title={row.title}
            aria-label={row.title}
            className='eink-bordered focus-visible:ring-base-content/25 block h-[158px] w-full overflow-hidden rounded-lg shadow-xs focus-visible:outline-hidden focus-visible:ring-2'
            onClick={() => onOpen(row)}
            onContextMenu={(event) => {
              event.preventDefault();
              onMenu(row, { x: event.clientX, y: event.clientY });
            }}
          >
            <Cover row={row} />
          </button>
        </li>
      ))}
      {data && data.total > SHOWN && (
        <li className='w-[108px] shrink-0'>
          <button
            type='button'
            className='eink-bordered bg-base-200 hover:bg-base-300 h-[158px] w-full rounded-lg px-2 text-sm'
            onClick={onAll}
          >
            {allLabel}
          </button>
        </li>
      )}
    </ul>
  );
};
