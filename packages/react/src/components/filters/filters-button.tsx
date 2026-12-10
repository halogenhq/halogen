import type { FilterValue } from '@halogenhq/core';
import { FilterIcon } from 'lucide-react';
import { lazy, type ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import type { FiltersProps } from '@/components/filters/table-filters';
import { AliasedIcon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

// The dropdown, the modal or the phone's sheet that opens the filters behind the button loads with the first list that
// has one.
const FiltersPopup = lazy(() =>
    import('@/components/filters/filters-popup').then((module) => ({ default: module.FiltersPopup })),
);

/**
 * A Filters button that counts the filters that apply, which opens them: in a dropdown, in a modal, or on a phone, in a
 * sheet, whose button says how many apply, as "Filters (2)".
 */
export function FiltersTrigger({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    return (
        <Suspense fallback={<FiltersButton values={props.values} sheet={sheet} disabled />}>
            <FiltersPopup {...props} sheet={sheet} />
        </Suspense>
    );
}

/** The button that opens the filters, with the count of those that apply. */
export function FiltersButton({
    values,
    sheet,
    ...props
}: ComponentProps<typeof Button> & { values: Record<string, FilterValue>; sheet: boolean }) {
    const t = useTranslator();
    const active = Object.keys(values).length;
    return (
        <Button variant="outline" {...props}>
            <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
            {sheet && active > 0 ? t('table.filters.count', { count: active }) : t('table.filters.label')}
            {!sheet && active > 0 && (
                <Badge variant="secondary" className="h-5 min-w-5 px-1">
                    <span aria-hidden="true">{active}</span>
                    <span className="sr-only">{t('table.filters.active', { count: active })}</span>
                </Badge>
            )}
        </Button>
    );
}
