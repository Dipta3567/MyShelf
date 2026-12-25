import React, { useState } from 'react';
import { BoxedList, SettingsSwitchRow } from '@/components/settings/primitives';
import { useTranslation } from '@/hooks/useTranslation';
import { eventDispatcher } from '@/utils/event';
import {
  getNetworkPolicy,
  type NetworkFeature,
  type NetworkPolicy,
  setNetworkPolicy,
} from './network';

/** One switch per feature that can go online, and one that stops them all. */
const NetworkSwitches: React.FC = () => {
  const _ = useTranslation();
  const [policy, setPolicy] = useState(getNetworkPolicy);

  const rows: { feature: NetworkFeature; label: string; description: string }[] = [
    {
      feature: 'dictionaries',
      label: _('Online Dictionaries'),
      description: _('Sends a word you look up to Wiktionary and Wikipedia.'),
    },
    {
      feature: 'onlineVoices',
      label: _('Microsoft Online Voices'),
      description: _('Sends the text being read aloud to Microsoft.'),
    },
    {
      feature: 'speechServer',
      label: _('My Own Speech Server'),
      description: _('Sends the text being read aloud to the server you set up.'),
    },
    {
      feature: 'onlineFonts',
      label: _('Online Fonts'),
      description: _('Loads extra fonts from Google Fonts and other font sites.'),
    },
    {
      feature: 'catalogs',
      label: _('Catalogs, Feeds and Web Pages'),
      description: _('Connects to the catalogs and pages you open.'),
    },
    {
      feature: 'readingSync',
      label: _('KOReader Sync'),
      description: _('Sends reading positions to the KOReader server you set up.'),
    },
  ];

  const save = (next: NetworkPolicy) => {
    setNetworkPolicy(next);
    setPolicy(next);
    // Offline mode also stops sharing on the local network.
    eventDispatcher.dispatch('localsend-prefs-changed');
  };

  return (
    <BoxedList title={_('Internet')} data-setting-id='settings.integrations.network'>
      <SettingsSwitchRow
        label={_('Offline Mode')}
        description={_('Blocks everything below, whatever its switch says.')}
        checked={policy.offline}
        onChange={() => save({ ...policy, offline: !policy.offline })}
      />
      {rows.map(({ feature, label, description }) => (
        <SettingsSwitchRow
          key={feature}
          label={label}
          description={description}
          checked={policy.allowed[feature]}
          disabled={policy.offline}
          onChange={() =>
            save({
              ...policy,
              allowed: { ...policy.allowed, [feature]: !policy.allowed[feature] },
            })
          }
        />
      ))}
    </BoxedList>
  );
};

export default NetworkSwitches;
