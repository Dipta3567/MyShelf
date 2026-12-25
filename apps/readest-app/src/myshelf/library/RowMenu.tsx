import React, { useEffect, useLayoutEffect, useRef, useState } from 'react';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { useKeyDownActions } from '@/hooks/useKeyDownActions';
import Menu from '@/components/Menu';
import MenuItem from '@/components/MenuItem';
import type { Row } from './api';
import { QUALITIES, STATUSES } from './labels';
import type { useFileActions } from './fileActions';
import { useLibraryScreen } from './store';

/** Everything I can do with one file. The same menu opens by right click, long press and "⋮". */
export const RowMenu: React.FC<{
  row: Row;
  at: { x: number; y: number };
  actions: ReturnType<typeof useFileActions>;
  onClose: () => void;
}> = ({ row, at, actions, onClose }) => {
  const _ = useTranslation();
  const { appService } = useEnv();
  const { setOpen, setSelected } = useLibraryScreen.getState();
  const box = useRef<HTMLDivElement>(null);
  const [place, setPlace] = useState({ left: at.x, top: at.y, ready: false });
  useKeyDownActions({ onCancel: onClose, elementRef: box });

  // Keep the menu inside the window.
  useLayoutEffect(() => {
    const size = box.current?.getBoundingClientRect();
    if (!size) return;
    setPlace({
      left: Math.max(8, Math.min(at.x, window.innerWidth - size.width - 8)),
      top: Math.max(8, Math.min(at.y, window.innerHeight - size.height - 8)),
      ready: true,
    });
  }, [at]);
  useEffect(() => {
    box.current?.querySelector<HTMLElement>('[role=menuitem]')?.focus();
  }, []);

  const files = [row.file];
  const pick = (run: () => unknown) => () => {
    onClose();
    void run();
  };
  const here = row.state === 'present';
  return (
    <div className='fixed inset-0 z-50' onClick={onClose} onContextMenu={(e) => e.preventDefault()}>
      <div
        ref={box}
        role='menu'
        aria-label={row.title}
        style={{ left: place.left, top: place.top, visibility: place.ready ? 'visible' : 'hidden' }}
        className='eink-bordered bg-base-100 absolute w-64 rounded-lg p-1.5 shadow-2xl'
        onClick={(event) => event.stopPropagation()}
      >
        <Menu className='max-h-[calc(100vh-32px)]!'>
          <MenuItem
            noIcon
            label={_('Read')}
            disabled={!here && row.identical < 2}
            onClick={pick(() => actions.read(files))}
          />
          <MenuItem
            noIcon
            label={_('About this book')}
            onClick={pick(() => setOpen({ what: 'details', file: row.file }))}
          />
          {row.work !== null && (
            <MenuItem
              noIcon
              label={_('Compare copies')}
              disabled={row.copies < 2}
              onClick={pick(() => setOpen({ what: 'versions', work: row.work! }))}
            />
          )}
          <MenuItem noIcon label={_('Select')} onClick={pick(() => setSelected(new Set(files)))} />
          <hr aria-hidden='true' className='border-base-200 my-1' />
          <MenuItem noIcon label={_('Reading status')}>
            <ul className='flex flex-col ps-2 before:hidden'>
              {STATUSES.map(([key, label]) => (
                <MenuItem
                  key={key}
                  label={_(label)}
                  toggled={row.status === key}
                  onClick={pick(() => actions.setStatus(files, key))}
                />
              ))}
            </ul>
          </MenuItem>
          <MenuItem noIcon label={_('Translation')}>
            <ul className='flex flex-col ps-2 before:hidden'>
              {QUALITIES.map(([key, label]) => (
                <MenuItem
                  key={key}
                  label={_(label)}
                  toggled={row.quality === key}
                  onClick={pick(() => actions.setQuality(files, key))}
                />
              ))}
            </ul>
          </MenuItem>
          <MenuItem
            noIcon
            label={row.favourite ? _('Remove from favourites') : _('Add to favourites')}
            onClick={pick(() => actions.setFavourite(files, !row.favourite))}
          />
          <MenuItem
            noIcon
            label={_('Tags, collections and groups…')}
            onClick={pick(() => actions.askTag(files))}
          />
          <hr aria-hidden='true' className='border-base-200 my-1' />
          {appService?.isDesktopApp && (
            <MenuItem
              noIcon
              label={_('Show in folder')}
              disabled={!here}
              onClick={pick(() => actions.showInFolder(row))}
            />
          )}
          <MenuItem
            noIcon
            label={_('Rename file…')}
            disabled={!here}
            onClick={pick(() => actions.askRename(row))}
          />
          <MenuItem
            noIcon
            label={_('Move file…')}
            disabled={!here}
            onClick={pick(() => actions.askMove(files))}
          />
          <MenuItem
            noIcon
            label={_('Copy file to…')}
            disabled={!here}
            onClick={pick(() => actions.copyTo(files))}
          />
          {actions.canSend && (
            <MenuItem
              noIcon
              label={_('Send to a nearby device…')}
              disabled={!here}
              onClick={pick(() => actions.sendNearby(files))}
            />
          )}
          {row.state === 'deleted' && (
            <MenuItem
              noIcon
              label={_('I moved this file…')}
              onClick={pick(() => actions.relocate(row))}
            />
          )}
          <MenuItem
            noIcon
            label={row.hidden ? _('Show again') : _('Hide from the list')}
            onClick={pick(() => actions.setHidden(files, !row.hidden))}
          />
          <MenuItem
            noIcon
            label={_('Remove from the list')}
            onClick={pick(() => actions.askRemove(files))}
          />
          <MenuItem
            noIcon
            label={_('Delete file…')}
            disabled={!here}
            onClick={pick(() => actions.askDelete(files, row))}
          />
        </Menu>
      </div>
    </div>
  );
};
