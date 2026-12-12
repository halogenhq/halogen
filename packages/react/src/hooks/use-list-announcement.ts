import type { ListAnnouncement } from '@ui-sdk/react/combobox';
import { useCallback } from 'react';
import { useTranslator } from '@/lib/i18n';

/**
 * What a combobox's or a command's list tells a screen reader, in the panel's language: the number of results once
 * typing pauses, that they're loading or that there are none, and the label of a removed chip. UI SDK's own words are
 * English.
 */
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
