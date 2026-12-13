import type { FilterValue } from '@halogenhq/core';
import { FilterIcon } from 'lucide-react';
import { lazy, type ComponentProps } from 'react';
import { Suspense } from '@/components/suspense';
import type { FiltersProps } from '@/components/filters/table-filters';
import { AliasedIcon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// The dropdown, the modal or the phone's sheet behind the button loads with the first list that has one.
const FiltersPopup = lazy(() =>
    import('@/components/filters/filters-popup').then((module) => ({ default: module.FiltersPopup })),
);

export function FiltersTrigger({ sheet, ...props }: FiltersProps & { sheet: boolean }) {
    return (
        <Suspense fallback={<FiltersButton values={props.values} disabled />}>
            <FiltersPopup {...props} sheet={sheet} />
        </Suspense>
    );
}

export function FiltersButton({
    values,
    className,
    ...props
}: ComponentProps<typeof Button> & { values: Record<string, FilterValue> }) {
    const t = useTranslator();
    const active = Object.keys(values).length;
    return (
        <Button
            variant="outline"
            className={cn('h-control', className)}
            aria-label={active > 0 ? t('table.filters.count', { count: active }) : undefined}
            {...props}
        >
            <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
            {t('table.filters.label')}
            {active > 0 && (
                <span className="filter-count" aria-hidden="true">
                    {active}
                </span>
            )}
        </Button>
    );
}
