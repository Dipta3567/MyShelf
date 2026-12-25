import clsx from 'clsx';
import React, { useCallback, useEffect, useRef, useState } from 'react';
import { useSearchParams } from 'next/navigation';
import { MdAdd, MdClose, MdSearch } from 'react-icons/md';
import { PiDotsThreeCircle, PiGear, PiSelectionAll } from 'react-icons/pi';
import AddFeedModal from '@/app/library/components/feeds/AddFeedModal';
import { InsideDialog } from './InsideDialog';
import { KidsScreen } from './KidsScreen';
import { LibrarySettingsDialog } from './LibrarySettingsDialog';
import { useRanges } from './useRanges';
import { NotebookDialog } from './NotebookDialog';
import { TextSearchDialog } from './TextSearchDialog';
import WifiSyncDialog from '@/myshelf/sync/WifiSyncDialog';
import { BackupWindow } from '@/app/library/components/BackupWindow';
import { CacheManagerWindow } from '@/app/library/components/CacheManagerWindow';
import ImportNovelDialog from '@/app/library/components/ImportNovelDialog';
import ImportPastedTextDialog from '@/app/library/components/ImportPastedTextDialog';
import { MigrateDataWindow } from '@/app/library/components/MigrateDataWindow';
import NowPlayingBar from '@/app/library/components/NowPlayingBar';
import { CatalogDialog } from '@/app/library/components/OPDSDialog';
import SettingsMenu from '@/app/library/components/SettingsMenu';
import WebSourcesDialog from '@/app/library/components/WebSourcesDialog';
import { useDragDropImport } from '@/app/library/hooks/useDragDropImport';
import { AboutWindow } from '@/components/AboutWindow';
import DropIndicator from '@/components/DropIndicator';
import Dropdown from '@/components/Dropdown';
import { KeyboardShortcutsHelp } from '@/components/KeyboardShortcutsHelp';
import LocalSendManager from '@/components/localsend/LocalSendManager';
import Menu from '@/components/Menu';
import MenuItem from '@/components/MenuItem';
import SettingsDialog from '@/components/settings/SettingsDialog';
import ReadingStatsDialog from '@/components/stats/ReadingStatsDialog';
import { Toast } from '@/components/Toast';
import { VocabularyDialog } from '@/components/vocabulary/VocabularyDialog';
import WindowButtons from '@/components/WindowButtons';
import { useEnv } from '@/context/EnvContext';
import { getLibraryViewSettings } from '@/helpers/settings';
import { useAppRouter } from '@/hooks/useAppRouter';
import { useAppUrlIngress } from '@/hooks/useAppUrlIngress';
import { useBackgroundTexture } from '@/hooks/useBackgroundTexture';
import { useClipUrlIngress } from '@/hooks/useClipUrlIngress';
import { useCustomFonts } from '@/hooks/useCustomFonts';
import type { SelectedFile } from '@/hooks/useFileSelector';
import { useHomeScreenWidgets } from '@/hooks/useHomeScreenWidgets';
import { useKeyDownActions } from '@/hooks/useKeyDownActions';
import { useOpenLaunchLinks } from '@/hooks/useOpenLaunchLinks';
import { useOpenWithBooks } from '@/hooks/useOpenWithBooks';
import useShortcuts from '@/hooks/useShortcuts';
import { useTheme } from '@/hooks/useTheme';
import { useTranslation } from '@/hooks/useTranslation';
import { useUICSS } from '@/hooks/useUICSS';
import { useWebBrowserDownloads } from '@/hooks/useWebBrowserDownloads';
import { fetchAndParseFeed } from '@/services/rss/feedClient';
import { createFeedBook, ensureFeedBookCover } from '@/services/rss/feedBook';
import { convertToEpubWithWorker } from '@/services/send/conversion/conversionWorker';
import { useLibraryStore } from '@/store/libraryStore';
import { useSettingsStore } from '@/store/settingsStore';
import { useThemeStore } from '@/store/themeStore';
import { eventDispatcher } from '@/utils/event';
import { stubTranslation as stub } from '@/utils/misc';
import { navigateToLibrary } from '@/utils/nav';
import { tauriHandleClose, tauriHandleToggleFullScreen, tauriQuitApp } from '@/utils/window';
import { toast, useLibraryActions } from './actions';
import { ask, errorText, type Group, type Row } from './api';
import { BookList } from './BookList';
import { ChangesList } from './ChangesList';
import { CompareDialog, MOST_COLUMNS, VersionsDialog } from './CompareDialog';
import { DetailsDialog } from './DetailsDialog';
import { useFileActions } from './fileActions';
import { FiltersDialog } from './FiltersDialog';
import { FoldersDialog } from './FoldersDialog';
import { GroupList } from './GroupList';
import { OnlineBooksDialog } from './OnlineBooksDialog';
import { TextButton } from './parts';
import { RowMenu } from './RowMenu';
import { NamesDialog, RemovedDialog, ShelvesDialog } from './SmallDialogs';
import { StatusLine } from './StatusLine';
import { useLibraryScreen, type CoverSize, type Layout, type Look } from './store';
import { Toolbar } from './Toolbar';
import { useImports } from './useImports';
import { usePages } from './usePages';
import { useStartup } from './useStartup';

/** Dialogs for books from the internet or from text. */
type Source = 'web' | 'novel' | 'text' | 'catalog' | 'online' | 'feed' | null;

const LAYOUTS: [Layout, string][] = [
  ['grid', stub('Covers')],
  ['list', stub('List')],
  ['table', stub('Table')],
];
const COVERS: [CoverSize, string][] = [
  ['s', stub('Small covers')],
  ['m', stub('Medium covers')],
  ['l', stub('Large covers')],
];

const LOOK_NAMES: [Look, string][] = [
  ['whole', stub('Show whole covers, without cutting')],
  ['only', stub('Covers without text')],
  ['pages', stub('Number of pages on covers')],
  ['rows', stub('Groups as rows of covers')],
  ['hide', stub('Hide all covers')],
];

const ViewMenu: React.FC<{ setIsDropdownOpen?: (open: boolean) => void }> = ({
  setIsDropdownOpen,
}) => {
  const _ = useTranslation();
  const {
    layout,
    cover,
    look,
    view,
    setLayout,
    setCover,
    toggleLook,
    setView,
    setOpen,
    setSelected,
  } = useLibraryScreen();
  const close = () => setIsDropdownOpen?.(false);
  return (
    <Menu
      className='dropdown-content no-triangle z-20 mt-2 max-w-[90vw] shadow-2xl'
      onCancel={close}
    >
      {LAYOUTS.map(([key, label]) => (
        <MenuItem
          key={key}
          label={_(label)}
          toggled={layout === key}
          onClick={() => setLayout(key)}
        />
      ))}
      <hr aria-hidden='true' className='border-base-200 my-1' />
      {COVERS.map(([key, label]) => (
        <MenuItem
          key={key}
          label={_(label)}
          disabled={layout !== 'grid'}
          toggled={cover === key}
          onClick={() => setCover(key)}
        />
      ))}
      {LOOK_NAMES.map(([key, label]) => (
        <MenuItem
          key={key}
          label={_(label)}
          disabled={(key === 'only' || key === 'pages') && layout !== 'grid'}
          toggled={look.includes(key)}
          onClick={() => toggleLook(key)}
        />
      ))}
      <hr aria-hidden='true' className='border-base-200 my-1' />
      <MenuItem
        label={_('One card for all copies of a book')}
        toggled={view.stack}
        onClick={() => setView({ stack: !view.stack })}
      />
      <MenuItem
        label={_('Show deleted files')}
        toggled={!view.hide_deleted}
        onClick={() => setView({ hide_deleted: !view.hide_deleted })}
      />
      <MenuItem
        label={_('Show hidden files')}
        toggled={view.show_hidden}
        onClick={() => setView({ show_hidden: !view.show_hidden })}
      />
      <hr aria-hidden='true' className='border-base-200 my-1' />
      <MenuItem
        noIcon={false}
        label={_('Select files')}
        onClick={() => {
          close();
          setSelected(new Set());
        }}
      />
      <MenuItem
        label={_('Notes of all books…')}
        onClick={() => {
          close();
          setOpen({ what: 'notes' });
        }}
      />
      <MenuItem
        label={_('Authors, tags and groups…')}
        onClick={() => {
          close();
          setOpen({ what: 'names' });
        }}
      />
      <MenuItem
        label={_('Library folders…')}
        onClick={() => {
          close();
          setOpen({ what: 'folders' });
        }}
      />
      <MenuItem
        label={_('Library settings…')}
        onClick={() => {
          close();
          setOpen({ what: 'settings' });
        }}
      />
    </Menu>
  );
};

const AddMenu: React.FC<{
  onFolder: () => void;
  onFiles: () => void;
  onSource: (source: Source) => void;
  setIsDropdownOpen?: (open: boolean) => void;
}> = ({ onFolder, onFiles, onSource, setIsDropdownOpen }) => {
  const _ = useTranslation();
  const pick = (run: () => void) => () => {
    setIsDropdownOpen?.(false);
    run();
  };
  return (
    <Menu
      className='dropdown-content no-triangle z-20 mt-2 max-w-[90vw] shadow-2xl'
      onCancel={() => setIsDropdownOpen?.(false)}
    >
      <MenuItem noIcon label={_('Add a folder with books')} onClick={pick(onFolder)} />
      <MenuItem noIcon label={_('Copy single files into the app')} onClick={pick(onFiles)} />
      <MenuItem
        noIcon
        label={_('Make a book from pasted text')}
        onClick={pick(() => onSource('text'))}
      />
      <hr aria-hidden='true' className='border-base-200 my-1' />
      <MenuItem
        noIcon
        label={_('Save a web page as a book')}
        onClick={pick(() => onSource('web'))}
      />
      <MenuItem
        noIcon
        label={_('Save a web novel as a book')}
        onClick={pick(() => onSource('novel'))}
      />
      <MenuItem
        noIcon
        label={_('Book catalogs (OPDS)')}
        onClick={pick(() => onSource('catalog'))}
      />
      <MenuItem
        noIcon
        label={_('Feeds and online books')}
        onClick={pick(() => onSource('online'))}
      />
    </Menu>
  );
};

const SearchBox: React.FC = () => {
  const _ = useTranslation();
  const search = useLibraryScreen((s) => s.view.search);
  const setView = useLibraryScreen((s) => s.setView);
  const setScreen = useLibraryScreen((s) => s.setScreen);
  const [text, setText] = useState(search);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  useEffect(() => setText(search), [search]);
  const change = (value: string) => {
    setText(value);
    if (timer.current) clearTimeout(timer.current);
    timer.current = setTimeout(() => {
      setScreen('books');
      setView({ search: value });
    }, 120);
  };
  return (
    <div className='exclude-title-bar-mousedown relative min-w-0 max-w-xl flex-1'>
      <MdSearch
        aria-hidden='true'
        size={19}
        className='text-base-content/55 pointer-events-none absolute inset-y-0 start-3 my-auto'
      />
      <input
        id='library-search'
        type='text'
        role='searchbox'
        value={text}
        autoComplete='off'
        spellCheck={false}
        aria-label={_('Search the library')}
        placeholder={_('Search titles, authors, files…')}
        title={_('Examples: author:rowling, -format:pdf, "exact words", dragon or phoenix')}
        onChange={(event) => change(event.target.value)}
        onKeyDown={(event) => {
          if (event.key === 'Escape') change('');
        }}
        className='search-input input bg-base-300/45 eink-bordered focus-visible:ring-base-content/15 h-9 w-full rounded-full border-0 pe-9 ps-10 text-sm focus:outline-hidden focus-visible:ring-2'
      />
      {text && (
        <button
          type='button'
          aria-label={_('Clear Search')}
          className='text-base-content/60 hover:text-base-content absolute inset-y-0 end-2.5 my-auto flex h-6 w-6 items-center justify-center'
          onClick={() => change('')}
        >
          <MdClose size={17} />
        </button>
      )}
    </div>
  );
};

const FirstRun: React.FC<{ onFolder: () => void }> = ({ onFolder }) => {
  const _ = useTranslation();
  return (
    <div className='bookshelf mx-auto flex h-full max-w-md flex-col items-center justify-center gap-4 px-6 text-center'>
      <h1 className='text-xl font-semibold'>{_('Add the folder with your books')}</h1>
      <p className='text-base-content/75 text-sm leading-relaxed'>
        {_(
          'MyShelf lists every EPUB, PDF and other book in it, and finds new files by itself. Your files stay where they are. They are never changed, and nothing goes to the internet.',
        )}
      </p>
      <TextButton tone='main' onClick={onFolder}>
        {_('Choose a folder')}
      </TextButton>
    </div>
  );
};

const SelectionBar: React.FC<{ actions: ReturnType<typeof useFileActions> }> = ({ actions }) => {
  const _ = useTranslation();
  const selected = useLibraryScreen((s) => s.selected);
  const view = useLibraryScreen((s) => s.view);
  const setSelected = useLibraryScreen((s) => s.setSelected);
  const setOpen = useLibraryScreen((s) => s.setOpen);
  if (!selected) return null;
  const files = [...selected];
  const none = files.length === 0;
  const all = async () => {
    try {
      setSelected(new Set(await ask<number[]>('ids', { view })));
    } catch (error) {
      toast('error', errorText(error));
    }
  };
  return (
    <div
      role='toolbar'
      aria-label={_('Selected files')}
      className='bg-base-100 border-base-300 flex shrink-0 items-center gap-2 overflow-x-auto border-t px-4 py-2'
    >
      <span className='shrink-0 text-sm font-medium'>
        {_('{{count}} selected', { count: files.length })}
      </span>
      <TextButton onClick={() => void all()}>{_('Select all')}</TextButton>
      <TextButton
        disabled={files.length < 2 || files.length > MOST_COLUMNS}
        title={_('Choose 2 to {{count}} files', { count: MOST_COLUMNS })}
        onClick={() => setOpen({ what: 'compare', files })}
      >
        {_('Compare')}
      </TextButton>
      <TextButton disabled={none} onClick={() => void actions.setStatus(files, 'finished')}>
        {_('Mark as finished')}
      </TextButton>
      <TextButton disabled={none} onClick={() => void actions.setFavourite(files, true)}>
        {_('Add to favourites')}
      </TextButton>
      <TextButton disabled={none} onClick={() => actions.askTag(files)}>
        {_('Tags and groups…')}
      </TextButton>
      <TextButton disabled={none} onClick={() => actions.askMove(files)}>
        {_('Move…')}
      </TextButton>
      <TextButton disabled={none} onClick={() => void actions.copyTo(files)}>
        {_('Copy to…')}
      </TextButton>
      {actions.canSend && (
        <TextButton disabled={none} onClick={() => void actions.sendNearby(files)}>
          {_('Send to a nearby device…')}
        </TextButton>
      )}
      <TextButton disabled={none} onClick={() => actions.askBundle(files)}>
        {_('Put into one file…')}
      </TextButton>
      <TextButton disabled={none} onClick={() => actions.askRemove(files)}>
        {_('Remove from the list')}
      </TextButton>
      <TextButton disabled={none} onClick={() => actions.askDelete(files)}>
        {_('Delete files…')}
      </TextButton>
      <TextButton className='ms-auto' onClick={() => setSelected(null)}>
        {_('Done')}
      </TextButton>
    </div>
  );
};

export const LibraryScreen: React.FC = () => {
  const _ = useTranslation();
  const router = useAppRouter();
  const searchParams = useSearchParams();
  const { envConfig, appService } = useEnv();
  const { settings, isSettingsDialogOpen, setSettingsDialogOpen } = useSettingsStore();
  const { safeAreaInsets: insets, isRoundedWindow } = useThemeStore();
  const { view, version, screen, tabs, status, open, restored, setOpen, backTo } =
    useLibraryScreen();
  const ranges = useRanges();
  const kids = useLibraryScreen((s) => s.kids);
  const header = useRef<HTMLDivElement>(null);
  const [menu, setMenu] = useState<{ row: Row; x: number; y: number } | null>(null);
  const [source, setSource] = useState<Source>(null);

  useTheme({ systemUIVisible: true, appThemeColor: 'base-200' });
  useUICSS();
  useCustomFonts();
  const { applyBackgroundTexture } = useBackgroundTexture();
  const texture = JSON.stringify(getLibraryViewSettings(settings));
  useEffect(() => {
    applyBackgroundTexture(envConfig, JSON.parse(texture));
  }, [envConfig, applyBackgroundTexture, texture]);
  useAppUrlIngress();
  useOpenWithBooks();
  useOpenLaunchLinks();
  useHomeScreenWidgets();
  useClipUrlIngress();
  useWebBrowserDownloads();

  const { error, waiting } = useStartup(searchParams?.toString() ?? '');
  const { run, addFolder } = useLibraryActions();
  const actions = useFileActions();
  const { busy, importFiles, pickFiles } = useImports();
  const { isDragging } = useDragDropImport();

  const atGroups = view.path.length < view.groups.length;
  const grouping = view.groups[view.path.length] ?? '';
  const groups = usePages<Group>('groups', view, atGroups && restored ? version : -1);
  const rows = usePages<Row>('rows', view, !atGroups && restored ? version : -1);
  const shown = atGroups ? groups : rows;
  const scrollKey = JSON.stringify([view.tab, view.search, view.groups, view.path, view.sort]);

  useEffect(() => {
    if (searchParams?.get('opds') === 'true') setSource('catalog');
  }, [searchParams]);

  // Files and folders dropped on the window.
  useEffect(() => {
    const onFiles = (event: CustomEvent) => {
      if (useLibraryScreen.getState().kids) return;
      const { files, skipped } = event.detail as { files: SelectedFile[]; skipped?: string[] };
      void importFiles(files, skipped);
    };
    const onFolder = async (event: CustomEvent) => {
      if (useLibraryScreen.getState().kids) return;
      const { path } = event.detail as { path: string };
      if (path) await run('add_root', { path, exclude: [] });
    };
    eventDispatcher.on('import-book-files', onFiles);
    eventDispatcher.on('import-book-directory', onFolder);
    return () => {
      eventDispatcher.off('import-book-files', onFiles);
      eventDispatcher.off('import-book-directory', onFolder);
    };
  }, [importFiles, run]);

  useShortcuts({
    onToggleFullscreen: () => tauriHandleToggleFullScreen().then(() => true),
    onCloseWindow: () => tauriHandleClose().then(() => true),
    onQuitApp: () => tauriQuitApp().then(() => true),
    onOpenFontLayoutSettings: () => setSettingsDialogOpen(true),
    onOpenBooks: () => {
      if (!kids) void pickFiles();
    },
  });
  // The Back key of Android goes one step back, before it leaves the app.
  useKeyDownActions({
    onCancel: () => {
      const state = useLibraryScreen.getState();
      if (state.selected) state.setSelected(null);
      else if (state.screen === 'changes') state.setScreen('books');
      else backTo(state.view.path.length - 1);
    },
    enabled:
      !!appService?.isAndroidApp &&
      !open &&
      !menu &&
      (view.path.length > 0 || screen === 'changes'),
  });

  const message = status?.message;
  useEffect(() => {
    if (!message) return;
    toast('info', message, 12000);
    ask('message_seen').catch((e) => console.warn('The message could not be marked as seen:', e));
  }, [message]);

  const openRow = useCallback(
    (row: Row) => {
      // One card for several copies leads to the copies, never straight to one of them.
      if (view.stack && row.copies > 1 && row.work !== null)
        setOpen({ what: 'versions', work: row.work });
      else if (row.state !== 'present' && row.identical < 2)
        setOpen({ what: 'details', file: row.file });
      else void actions.read([row.file]);
    },
    // eslint-disable-next-line react-hooks/exhaustive-deps
    [view.stack, setOpen, actions.read],
  );

  if (!appService || !insets || waiting) return <div className='full-height bg-base-200' />;
  if (kids) return <KidsScreen />;

  const close = () => setOpen(null);
  const saveBook = async (file: File) => (await importFiles([{ file }])).length > 0;
  const empty = tabs !== null && tabs.all === 0 && tabs.deleted === 0 && !status?.status.stage;
  return (
    <div
      aria-label={_('Your Library')}
      className={clsx(
        'library-page text-base-content full-height flex select-none flex-col overflow-hidden',
        settings.globalViewSettings?.isEink ? 'bg-base-100' : 'bg-base-200',
        appService.hasRoundedWindow && isRoundedWindow && 'window-border rounded-window',
      )}
      style={{
        paddingTop: insets.top,
        paddingBottom: insets.bottom,
        paddingLeft: insets.left,
        paddingRight: insets.right,
      }}
    >
      <header
        ref={header}
        aria-label={_('Library Header')}
        className={clsx(
          'titlebar z-30 flex h-[52px] w-full shrink-0 items-center gap-2 px-4',
          appService.hasTrafficLight && 'ps-20',
        )}
      >
        <SearchBox />
        <div className='ms-auto flex shrink-0 items-center gap-1.5'>
          <Dropdown
            label={_('Add books')}
            className='exclude-title-bar-mousedown dropdown-bottom dropdown-end'
            buttonClassName='btn btn-ghost h-9 min-h-9 w-9 p-0'
            toggleButton={<MdAdd role='none' size={22} />}
          >
            <AddMenu
              onFolder={() => void addFolder()}
              onFiles={() => void pickFiles()}
              onSource={setSource}
            />
          </Dropdown>
          <button
            type='button'
            aria-label={_('Select files')}
            title={_('Select files')}
            className='exclude-title-bar-mousedown btn btn-ghost hidden h-9 min-h-9 w-9 p-0 sm:flex'
            onClick={() => {
              const state = useLibraryScreen.getState();
              state.setSelected(state.selected ? null : new Set());
            }}
          >
            <PiSelectionAll role='none' size={20} />
          </button>
          <Dropdown
            label={_('View Menu')}
            className='exclude-title-bar-mousedown dropdown-bottom dropdown-end'
            buttonClassName='btn btn-ghost h-9 min-h-9 w-9 p-0'
            toggleButton={<PiDotsThreeCircle role='none' size={21} />}
          >
            <ViewMenu />
          </Dropdown>
          <Dropdown
            label={_('Settings Menu')}
            className='exclude-title-bar-mousedown dropdown-bottom dropdown-end'
            buttonClassName='btn btn-ghost h-9 min-h-9 w-9 p-0'
            toggleButton={<PiGear role='none' size={20} />}
          >
            <SettingsMenu />
          </Dropdown>
          {appService.hasWindowBar && (
            <WindowButtons
              headerRef={header}
              showMinimize={!appService.hasTrafficLight}
              showMaximize={!appService.hasTrafficLight}
              showClose={!appService.hasTrafficLight}
            />
          )}
        </div>
      </header>
      <Toolbar />
      <main
        className={clsx('drop-zone bg-base-100 relative min-h-0 flex-1', isDragging && 'drag-over')}
      >
        <DropIndicator />
        {error ? (
          <p role='alert' className='bookshelf p-6 text-sm'>
            {error}
          </p>
        ) : screen === 'changes' ? (
          <ChangesList actions={actions} />
        ) : empty ? (
          <FirstRun onFolder={() => void addFolder()} />
        ) : shown.ready && shown.error ? (
          <p role='alert' className='bookshelf p-6 text-sm'>
            {shown.error}
          </p>
        ) : shown.ready && shown.total === 0 ? (
          <div className='bookshelf text-base-content/75 p-10 text-center text-sm'>
            <p>
              {status?.status.stage ? _('Looking for your books…') : _('No file fits this view')}
            </p>
            {(view.search || view.rules.length > 0) && (
              <TextButton
                className='mt-3'
                onClick={() => useLibraryScreen.getState().setView({ search: '', rules: [] })}
              >
                {_('Show everything')}
              </TextButton>
            )}
          </div>
        ) : !shown.ready ? (
          <div className='h-full' />
        ) : atGroups ? (
          <GroupList
            pages={groups}
            grouping={grouping}
            ranges={ranges}
            scrollKey={scrollKey}
            onOpen={openRow}
            onMenu={(row, at) => setMenu({ row, ...at })}
          />
        ) : (
          <BookList
            pages={rows}
            onOpen={openRow}
            onMenu={(row, at) => setMenu({ row, ...at })}
            scrollKey={scrollKey}
          />
        )}
        {busy && (
          <div
            role='status'
            className='eink-bordered bg-base-100 absolute inset-x-0 bottom-4 mx-auto w-fit rounded-full px-4 py-2 text-sm shadow-lg'
          >
            {_('Saving books in the app…')}
          </div>
        )}
      </main>
      <SelectionBar actions={actions} />
      <StatusLine shown={screen === 'books' ? shown : null} />

      {menu && (
        <RowMenu
          row={menu.row}
          at={{ x: menu.x, y: menu.y }}
          actions={actions}
          onClose={() => setMenu(null)}
        />
      )}
      {open?.what === 'details' && (
        <DetailsDialog key={open.file} file={open.file} actions={actions} onClose={close} />
      )}
      {open?.what === 'versions' && (
        <VersionsDialog work={open.work} actions={actions} onClose={close} />
      )}
      {open?.what === 'compare' && (
        <CompareDialog files={open.files} actions={actions} onClose={close} />
      )}
      {open?.what === 'folders' && <FoldersDialog onClose={close} />}
      {open?.what === 'filters' && <FiltersDialog onClose={close} />}
      {open?.what === 'shelves' && <ShelvesDialog onClose={close} />}
      {open?.what === 'removed' && <RemovedDialog onClose={close} />}
      {open?.what === 'inside' && <InsideDialog file={open.file} onClose={close} />}
      {open?.what === 'settings' && <LibrarySettingsDialog onClose={close} />}
      {open?.what === 'text' && <TextSearchDialog onClose={close} />}
      {open?.what === 'notes' && <NotebookDialog onClose={close} />}
      {open?.what === 'names' && <NamesDialog onClose={close} />}
      {actions.dialogs}

      {source === 'online' && (
        <OnlineBooksDialog onAddFeed={() => setSource('feed')} onClose={() => setSource(null)} />
      )}
      <AddFeedModal
        isOpen={source === 'feed'}
        onClose={() => setSource(null)}
        onSubmit={async (url: string) => {
          const book = createFeedBook(url, await fetchAndParseFeed(url));
          book.coverImageUrl = await ensureFeedBookCover(appService, book);
          await useLibraryStore.getState().updateBooks(envConfig, [book]);
          toast('success', _('Subscribed to "{{title}}"', { title: book.title }));
        }}
      />
      {source === 'catalog' && (
        <CatalogDialog
          onClose={() => {
            setSource(null);
            const params = new URLSearchParams(window.location.search);
            params.delete('opds');
            navigateToLibrary(router, params.toString());
          }}
        />
      )}
      <WebSourcesDialog
        isOpen={source === 'web'}
        onClose={() => setSource(null)}
        onClip={async (page) => {
          const { file } = await convertToEpubWithWorker({ kind: 'page', ...page });
          await saveBook(file);
        }}
      />
      <ImportNovelDialog
        isOpen={source === 'novel'}
        onClose={() => setSource(null)}
        onImport={async (file) => {
          await saveBook(file);
        }}
      />
      <ImportPastedTextDialog
        isOpen={source === 'text'}
        onClose={() => setSource(null)}
        onImport={saveBook}
      />
      <NowPlayingBar isSelectMode={false} />
      <AboutWindow />
      <ReadingStatsDialog />
      <VocabularyDialog />
      <KeyboardShortcutsHelp />
      <LocalSendManager />
      <MigrateDataWindow />
      <BackupWindow />
      <WifiSyncDialog />
      <CacheManagerWindow />
      {isSettingsDialogOpen && <SettingsDialog bookKey='' />}
      <Toast />
    </div>
  );
};
