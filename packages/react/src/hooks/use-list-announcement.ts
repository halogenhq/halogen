import type { ListAnnouncement } from '@ui-sdk/react/combobox';
import { useCallback } from 'react';
import { useTranslator } from '@/lib/i18n';

/**
 * The words a searchable list announces, in the panel's language, for UI SDK's `announcement` on a combobox or a
 * command list: the number of results once typing pauses, that they're loading, or the chip that was removed.
 */
export function useListAnnouncement() {
    const t = useTranslator();
    return useCallback(
        (change: ListAnnouncement) => {
            if (change.type === 'removed') return t('controls.removed', { label: change.label });
            if (change.loading) return t('controls.loading');
            return change.count === 0 ? t('controls.no_results') : t('controls.results', { count: change.count });
        },
        [t],
    );
}
