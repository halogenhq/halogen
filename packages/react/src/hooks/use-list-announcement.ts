import type { ListAnnouncement } from '@ui-sdk/react/combobox';
import { useCallback } from 'react';
import { useTranslator } from '@/lib/i18n';

// UI SDK's own words are English, so this gives a list's in the panel's language.
export function useListAnnouncement(): (change: ListAnnouncement) => string {
    const t = useTranslator();
    return useCallback(
        (change: ListAnnouncement) => {
            if (change.type === 'removed') return t('controls.removed', { label: change.label });
            if (change.loading) return t('controls.pending');
            return change.count > 0 ? t('controls.results', { count: change.count }) : t('controls.no_results');
        },
        [t],
    );
}
