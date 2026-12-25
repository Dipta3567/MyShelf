import type { IconType } from 'react-icons';
import { LuBookA } from 'react-icons/lu';
import { PiNotePencil } from 'react-icons/pi';
import { RiQuillPenLine } from 'react-icons/ri';

import type { TranslationFunc } from '@/hooks/useTranslation';
import type { NotebookTab } from '@/store/notebookStore';

interface NotebookTabInfo {
  // The tab's button in the tab bar.
  label: string;
  icon: IconType;
  // The sidebar header while the tab is open.
  title: string;
  titleIcon: IconType;
  // The tab's settings, opened from a gear in the sidebar header.
  settings?: { id: string; label: string };
}

export const getNotebookTabs = (_: TranslationFunc): Record<NotebookTab, NotebookTabInfo> => ({
  notes: { label: _('Notes'), icon: PiNotePencil, title: _('Notebook'), titleIcon: RiQuillPenLine },
  dictionary: {
    label: _('Dictionary'),
    icon: LuBookA,
    title: _('Dictionary'),
    titleIcon: LuBookA,
    settings: { id: 'settings.language.dictionaries.manage', label: _('Manage Dictionaries') },
  },
});
