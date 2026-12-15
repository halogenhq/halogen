import { type Filter, type FilterIndicator, type FilterValue } from '@halogenhq/core';
import { formFilterRecord, indicatorOf } from '@halogenhq/core/filters';
import { FilterChips, type FilterChip } from '@/components/patterns/filter-button';
import { Button } from '@/components/ui/button';
import type { FilterLabels } from '@/hooks/use-filter-labels';
import { useTranslator } from '@/lib/i18n';

type Props = {
    filters: Filter[];
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    /** The chips that the server gives a custom filter's input, by filter name, as its `indicators` say. */
    indicators?: Record<string, FilterIndicator[]>;
    onChange: (name: string, value: FilterValue | undefined) => void;
    onReset: () => void;
};

/**
 * A chip for each filter that filters the table, which removes it, and a Reset that removes them all. A custom filter
 * shows the chips that its `indicators` give instead: one that names a field of its form clears that field alone, and
 * one that isn't removable has no button.
 */
export function FilterIndicators({ filters, values, labels, indicators = {}, onChange, onReset }: Props) {
    const t = useTranslator();
    const active = filters.filter((filter) => values[filter.name] !== undefined);
    if (!active.length) return null;

    const clearing = (name: string, field: string | null | undefined) => () => {
        if (!field) return onChange(name, undefined);
        const { [field]: _, ...rest } = formFilterRecord(values[name]);
        onChange(name, Object.keys(rest).length ? rest : undefined);
    };

    const chips = active.flatMap((filter): FilterChip[] => {
        const own = indicators[filter.name];
        if (own?.length)
            return own.map((indicator, index) => ({
                key: `${filter.name}-${index}`,
                label: indicator.label,
                onRemove: indicator.removable ? clearing(filter.name, indicator.field) : null,
            }));
        const label = indicatorOf(filter, values[filter.name], labels[filter.name] ?? {}, t);
        return [{ key: filter.name, label, onRemove: clearing(filter.name, null) }];
    });

    return (
        <FilterChips chips={chips}>
            <Button variant="link" size="sm" className="h-6 px-1 text-primary-text" onClick={onReset}>
                {t('table.filters.reset')}
            </Button>
        </FilterChips>
    );
}
