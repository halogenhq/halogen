import type { Filter, FilterValue } from '@halogenhq/core';
import { unreadFilters } from '@halogenhq/core/filters';
import { usePage } from '@inertiajs/react';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

type Props = { filters: Filter[]; kept: Record<string, FilterValue>; namespace?: string };

// A link's filters that the server couldn't read, which the list would leave out in silence. A component of its own, as
// the page's address renders it again.
export function UnreadFilters(props: Props) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const notice = unreadFilters(props, usePage().url, t, locale);
    return (
        notice && (
            <p role="status" className="text-sm text-muted-foreground">
                {notice}
            </p>
        )
    );
}
