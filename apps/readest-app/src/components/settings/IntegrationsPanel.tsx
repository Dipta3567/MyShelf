import clsx from 'clsx';
import React, { useEffect, useState } from 'react';
import { MdChevronRight } from 'react-icons/md';
import { RiBookOpenLine, RiMarkdownLine, RiRssLine, RiWifiLine } from 'react-icons/ri';
import { useEnv } from '@/context/EnvContext';
import { useTranslation } from '@/hooks/useTranslation';
import { useSettingsStore } from '@/store/settingsStore';
import { useCustomOPDSStore } from '@/store/customOPDSStore';
import { useLocalSendStore } from '@/store/localsendStore';
import { CatalogManager } from '@/app/opds/components/CatalogManager';
import { isTauriAppPlatform } from '@/services/environment';
import { getLocalSendAlias, isLocalSendEnabled } from '@/services/localsend/devicePrefs';
import { eventDispatcher } from '@/utils/event';
import KOSyncForm from './integrations/KOSyncForm';
import ObsidianForm from './integrations/ObsidianForm';
import LocalSendForm from './integrations/LocalSendForm';
import SubPageHeader from './SubPageHeader';
import NetworkSwitches from '@/myshelf/NetworkSwitches';
import { SectionTitle, SettingLabel } from './primitives';

const SUB_PAGES = ['kosync', 'obsidian', 'opds', 'localsend'] as const;
type SubPage = (typeof SUB_PAGES)[number];

/** Connections MyShelf keeps. Each one is off until the user sets it up. */
const IntegrationsPanel: React.FC = () => {
  const _ = useTranslation();
  const { envConfig, appService } = useEnv();
  const { settings, requestedSubPage, setRequestedSubPage } = useSettingsStore();
  const opdsCount = useCustomOPDSStore((s) => s.catalogs).filter((c) => !c.deletedAt).length;
  const localSendAlias = useLocalSendStore((s) => s.status?.alias);
  const [localSendEnabled, setLocalSendEnabled] = useState(isLocalSendEnabled);
  const [subPage, setSubPage] = useState<SubPage | null>(null);
  const goBack = () => setSubPage(null);

  useEffect(() => {
    const onPrefsChanged = () => setLocalSendEnabled(isLocalSendEnabled());
    eventDispatcher.on('localsend-prefs-changed', onPrefsChanged);
    return () => eventDispatcher.off('localsend-prefs-changed', onPrefsChanged);
  }, []);

  useEffect(() => {
    void useCustomOPDSStore.getState().loadCustomOPDSCatalogs(envConfig);
  }, [envConfig]);

  // Another screen can ask for a sub-page before it opens the settings.
  useEffect(() => {
    if (!requestedSubPage) return;
    const page = SUB_PAGES.find((name) => name === requestedSubPage);
    if (page) setSubPage(page);
    setRequestedSubPage(null);
  }, [requestedSubPage, setRequestedSubPage]);

  if (subPage) {
    return (
      <div className='my-4 w-full'>
        {subPage === 'kosync' && <KOSyncForm onBack={goBack} />}
        {subPage === 'obsidian' && <ObsidianForm onBack={goBack} />}
        {subPage === 'localsend' && <LocalSendForm onBack={goBack} />}
        {subPage === 'opds' && (
          <>
            <SubPageHeader
              parentLabel={_('Integrations')}
              currentLabel={_('OPDS Catalogs')}
              description={_('Browse and download books from online catalogs.')}
              onBack={goBack}
            />
            <CatalogManager inSubPage />
          </>
        )}
      </div>
    );
  }

  const koSyncStatus = settings.kosync?.enabled
    ? settings.kosync.username
      ? _('Connected as {{user}}', { user: settings.kosync.username })
      : _('Connected')
    : _('Not connected');
  const localSendName = localSendAlias || getLocalSendAlias();
  const localSendStatus = !localSendEnabled
    ? _('Off')
    : localSendName
      ? _('Visible as {{name}}', { name: localSendName })
      : _('On');

  return (
    <div className='my-4 w-full space-y-6'>
      <div className='w-full px-4'>
        <h2 className='mb-1.5 text-lg font-semibold tracking-tight'>{_('Integrations')}</h2>
        <p className='text-base-content/70 text-sm leading-relaxed'>
          {_('Everything here is off until you turn it on.')}
        </p>
      </div>

      <NetworkSwitches />

      {isTauriAppPlatform() && (
        <Section title={_('Local Network')} id='settings.integrations.localsend'>
          <IntegrationRow
            icon={RiWifiLine}
            title={_('Nearby BookDrop')}
            status={localSendStatus}
            onClick={() => setSubPage('localsend')}
          />
        </Section>
      )}

      <Section title={_('Reading Sync')} id='settings.integrations.sync'>
        <IntegrationRow
          icon={RiBookOpenLine}
          title={_('KOReader')}
          status={koSyncStatus}
          onClick={() => setSubPage('kosync')}
        />
        {/* Writes into a local vault folder. */}
        {(appService?.isDesktopApp || appService?.isAndroidApp) && (
          <IntegrationRow
            icon={RiMarkdownLine}
            title={_('Obsidian')}
            status={settings.obsidian?.enabled && settings.obsidian.folder ? _('On') : _('Off')}
            onClick={() => setSubPage('obsidian')}
          />
        )}
      </Section>

      <Section title={_('Content Sources')} id='settings.integrations.catalogs'>
        <IntegrationRow
          icon={RiRssLine}
          title={_('OPDS Catalogs')}
          status={opdsCount > 0 ? _('{{count}} catalog', { count: opdsCount }) : _('No catalogs')}
          onClick={() => setSubPage('opds')}
        />
      </Section>
    </div>
  );
};

const Section: React.FC<{ title: string; id: string; children: React.ReactNode }> = ({
  title,
  id,
  children,
}) => (
  <div className='w-full' data-setting-id={id}>
    <SectionTitle className='mb-2'>{title}</SectionTitle>
    <div className='card eink-bordered border-base-200 bg-base-100 overflow-hidden border'>
      <div className='divide-base-200 divide-y'>{children}</div>
    </div>
  </div>
);

interface IntegrationRowProps {
  icon: React.ElementType;
  title: string;
  status: string;
  onClick: () => void;
}

const IntegrationRow: React.FC<IntegrationRowProps> = ({ icon: Icon, title, status, onClick }) => (
  <button
    type='button'
    onClick={onClick}
    className={clsx(
      'group flex w-full items-center gap-3 px-4 py-3 text-left',
      'transition-colors duration-150',
      'focus-visible:ring-base-content/15 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-inset',
    )}
  >
    <span
      className={clsx(
        'flex h-9 w-9 shrink-0 items-center justify-center rounded-full',
        'bg-base-200 text-base-content/70',
        'transition-colors duration-150',
        'group-hover:bg-base-300/70',
      )}
    >
      <Icon className='h-5 w-5' />
    </span>
    <div className='flex min-w-0 flex-1 flex-col gap-0.5'>
      <SettingLabel>{title}</SettingLabel>
      <span className='text-base-content/65 truncate text-[0.85em]'>{status}</span>
    </div>
    <MdChevronRight className='text-base-content/50 h-5 w-5 shrink-0' />
  </button>
);

export default IntegrationsPanel;
