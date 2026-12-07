import type { Breakpoints, Filter, FilterValue } from '@halogenhq/core';
import { FilterIcon } from 'lucide-react';
import { lazy, Suspense, useId, type CSSProperties } from 'react';
import { gridColumns, GridLayout } from '@/components/fields/grid';
import type { FilterProps } from '@/components/filters/filter-select';
import { QueryFilter } from '@/components/filters/query-filter';
import { SelectFilter } from '@/components/filters/select-filter';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import { AliasedIcon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import type { FilterLabels } from '@/hooks/use-filter-labels';
import { useTranslator } from '@/lib/i18n';

// The date filter's calendar loads with the first list that has one.
const DateFilter = lazy(() =>
    import('@/components/filters/date-filter').then((module) => ({ default: module.DateFilter })),
);

type Props = {
    filters: Filter[];
    /** The columns the filters take at each breakpoint, the table's `filtersFormColumns`. */
    columns?: Breakpoints<number> | null;
    /** The `filter[..]` values of the query string, by filter name. */
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    /** The URL of the resource, under which a relationship filter searches its options. */
    optionsUrl: string;
    onChange: (name: string, value: FilterValue | undefined) => void;
    onReset: () => void;
};

/** The columns of the filters above the table without `filtersFormColumns`. */
const ABOVE_COLUMNS: Breakpoints<number> = { sm: 2, lg: 4 };

/** The columns of the filters in the dropdown without `filtersFormColumns`. */
const DROPDOWN_COLUMNS: Breakpoints<number> = { default: 1 };

/** How wide each column of the dropdown's filters is, in rem. */
const DROPDOWN_COLUMN_REM = 18;

/**
 * A table's filters above its records, in a grid of equal columns that the table's `filtersFormColumns` sets, each
 * with its label above its control, as a group named "Filters".
 */
export function FiltersGrid({ columns, ...props }: Props) {
    const t = useTranslator();
    return (
        <GridLayout
            role="group"
            aria-label={t('table.filters.label')}
            columns={gridColumns(columns ?? ABOVE_COLUMNS)}
            className="gap-x-4 gap-y-3"
        >
            <FilterControls {...props} />
        </GridLayout>
    );
}

/**
 * A table's filters in a dropdown behind a Filters button, which counts those that filter the table. The dropdown is
 * headed "Filters", with a Reset beside the heading, and lays the filters out as the grid above the table does, one
 * column without `filtersFormColumns`, each column as wide as the others.
 */
export function FiltersDropdown({ columns, ...props }: Props) {
    const t = useTranslator();
    const heading = useId();
    const tracks = gridColumns(columns ?? DROPDOWN_COLUMNS);
    const widest = Math.max(...Object.values(tracks));
    const active = props.filters.filter((filter) => props.values[filter.name] !== undefined).length;
    return (
        <Popover>
            <PopoverTrigger render={<Button variant="outline" />}>
                <AliasedIcon alias="tablesFiltersTriggerButton" fallback={FilterIcon} />
                {t('table.filters.label')}
                {active > 0 && (
                    <Badge variant="secondary" className="h-5 min-w-5 px-1">
                        <span aria-hidden="true">{active}</span>
                        <span className="sr-only">{t('table.filters.active', { count: active })}</span>
                    </Badge>
                )}
            </PopoverTrigger>
            <PopoverContent
                align="end"
                aria-labelledby={heading}
                className="w-[min(var(--filters-width),calc(100vw-var(--spacing)*4))] gap-3 p-4"
                style={{ '--filters-width': `${widest * DROPDOWN_COLUMN_REM}rem` } as CSSProperties}
            >
                <div className="flex min-h-8 items-center justify-between gap-2">
                    <h2 id={heading} className="font-medium">
                        {t('table.filters.label')}
                    </h2>
                    {active > 0 && (
                        <Button variant="link" size="sm" className="px-0 text-danger-text" onClick={props.onReset}>
                            {t('table.filters.reset')}
                        </Button>
                    )}
                </div>
                <GridLayout columns={tracks} className="gap-x-4 gap-y-3">
                    <FilterControls {...props} />
                </GridLayout>
            </PopoverContent>
        </Popover>
    );
}

/** Each filter's control, which the component its schema names draws. Unknown components draw nothing. */
function FilterControls({ filters, values, labels, optionsUrl, onChange }: Omit<Props, 'columns' | 'onReset'>) {
    return filters.map((filter) => (
        <FilterControl
            key={filter.name}
            filter={filter}
            value={values[filter.name]}
            onChange={(value) => onChange(filter.name, value)}
            labels={labels[filter.name] ?? {}}
            optionsUrl={optionsUrl}
        />
    ));
}

/** A filter's label above its control, which it names. A checkbox or a switch has its label beside it instead. */
function FilterControl(props: Omit<FilterProps, 'labelId'>) {
    const labelId = useId();
    const { filter } = props;
    const control = filterControl({ ...props, labelId });
    if (!control) return null;
    if (filter.component === 'QueryFilter') return <div className="flex flex-col justify-end">{control}</div>;
    return (
        <div className="flex min-w-0 flex-col gap-1.5">
            <span id={labelId} className="text-sm font-medium">
                {filter.label}
            </span>
            {control}
        </div>
    );
}

function filterControl(props: FilterProps) {
    switch (props.filter.component) {
        case 'TernaryFilter':
            return <TernaryFilter {...props} />;
        case 'SelectFilter':
            return <SelectFilter {...props} />;
        case 'QueryFilter':
            return <QueryFilter {...props} />;
        case 'DateFilter':
            return (
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-(--control-h) w-full" />}>
                    <DateFilter {...props} />
                </Suspense>
            );
        default:
            return null;
    }
}
