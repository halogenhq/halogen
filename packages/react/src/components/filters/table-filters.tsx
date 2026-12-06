import type { Filter, FiltersLayout, FilterValue } from '@halogenhq/core';
import { FilterIcon } from 'lucide-react';
import { DateFilter } from '@/components/filters/date-filter';
import type { FilterProps } from '@/components/filters/filter-select';
import { QueryFilter } from '@/components/filters/query-filter';
import { SelectFilter } from '@/components/filters/select-filter';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import { AliasedIcon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import type { FilterLabels } from '@/hooks/use-filter-labels';
import { useTranslator } from '@/lib/i18n';

type Props = {
    filters: Filter[];
    layout?: FiltersLayout | null;
    /** The `filter[..]` values of the query string, by filter name. */
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    /** The URL of the resource, under which a relationship filter searches its options. */
    optionsUrl: string;
    onChange: (name: string, value: FilterValue | undefined) => void;
    onReset: () => void;
};

/** The most filters that show above the table without a layout; more show in a popover. */
const MAX_INLINE_FILTERS = 3;

/**
 * A table's filters, each rendered by the component its schema names, above the table or in a popover behind a
 * Filters button, as their `layout` says. Unknown components render nothing.
 */
export function TableFilters({ filters, layout, values, labels, optionsUrl, onChange, onReset }: Props) {
    const t = useTranslator();
    const controls = filters.map((filter) => {
        const props: FilterProps = {
            filter,
            value: values[filter.name],
            onChange: (value) => onChange(filter.name, value),
            labels: labels[filter.name] ?? {},
            optionsUrl,
        };
        switch (filter.component) {
            case 'TernaryFilter':
                return <TernaryFilter key={filter.name} {...props} />;
            case 'SelectFilter':
                return <SelectFilter key={filter.name} {...props} />;
            case 'QueryFilter':
                return <QueryFilter key={filter.name} {...props} />;
            case 'DateFilter':
                return <DateFilter key={filter.name} {...props} />;
            default:
                return null;
        }
    });
    const inPopover = layout === 'dropdown' || (!layout && filters.length > MAX_INLINE_FILTERS);
    if (!inPopover) return controls;

    const active = filters.filter((filter) => values[filter.name] !== undefined).length;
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
            <PopoverContent align="start" className="w-auto gap-3">
                {controls}
                {active > 0 && (
                    <Button variant="link" size="sm" className="self-start px-0" onClick={onReset}>
                        {t('table.filters.reset')}
                    </Button>
                )}
            </PopoverContent>
        </Popover>
    );
}
