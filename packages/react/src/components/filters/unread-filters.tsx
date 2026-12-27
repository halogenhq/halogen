import type { Filter, FilterValue } from '@halogenhq/core';
import { unreadFilters } from '@halogenhq/core/filters';
import { useFormattingLocale } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { usePageUrl } from '@/lib/panel-context';

type Props = { filters: Filter[]; kept: Record<string, FilterValue>; namespace?: string };

// A link's filters that the server couldn't read, which the list would leave out in silence.
export function UnreadFilters(props: Props) {
    const t = useTranslator();
    const locale = useFormattingLocale();
    const notice = unreadFilters(props, usePageUrl(), t, locale);
    return (
        notice && (
            <p role="status" className="text-sm text-muted-foreground">
                {notice}
            </p>
        )
    );
}
