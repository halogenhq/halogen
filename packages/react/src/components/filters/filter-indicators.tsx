import { type Filter, type FilterIndicator, type FilterValue } from '@halogenhq/core';
import { formFilterRecord, indicatorOf } from '@halogenhq/core/filters';
import { XIcon } from 'lucide-react';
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

    const chip = (key: string, indicator: string, remove: (() => void) | null) => (
        <li key={key} className="filter-chip">
            <span data-filter-chip-label="">{indicator}</span>
            {remove && (
                <Button
                    variant="ghost"
                    size="icon-xs"
                    className="relative hit-area"
                    aria-label={t('table.filters.remove', { indicator })}
                    onClick={remove}
                >
                    <XIcon aria-hidden="true" />
                </Button>
            )}
        </li>
    );
    const clearing = (name: string, field: string | null | undefined) => () => {
        if (!field) return onChange(name, undefined);
        const { [field]: _, ...rest } = formFilterRecord(values[name]);
        onChange(name, Object.keys(rest).length ? rest : undefined);
    };

    return (
        <div className="flex flex-wrap items-center gap-2">
            <ul className="filter-chips" aria-label={t('table.filters.label')}>
                {active.flatMap((filter) => {
                    const own = indicators[filter.name];
                    if (own?.length)
                        return own.map((indicator, index) =>
                            chip(
                                `${filter.name}-${index}`,
                                indicator.label,
                                indicator.removable ? clearing(filter.name, indicator.field) : null,
                            ),
                        );
                    const indicator = indicatorOf(filter, values[filter.name], labels[filter.name] ?? {}, t);
                    return [chip(filter.name, indicator, clearing(filter.name, null))];
                })}
            </ul>
            <Button variant="link" size="sm" className="h-6 px-1 text-primary-text" onClick={onReset}>
                {t('table.filters.reset')}
            </Button>
        </div>
    );
}
