import type { Filter, FilterIndicator, FilterValue } from '@halogenhq/core';
import {
    formFilterRecord,
    indicatorOf,
    isBuiltinFilter,
    isCustomFilter,
    isOnOff,
    type FilterLabels,
} from '@halogenhq/core/filters';
import { PlusIcon } from 'lucide-react';
import { useState } from 'react';
import { AddFilterMenu } from '@/components/filters/add-filter-menu';
import { QuickFilter } from '@/components/filters/quick-filter';
import { FilterChips, type FilterChip } from '@/components/patterns/filter-button';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

type Props = {
    filters: Filter[];
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    // The chips that the server gives a custom filter's input, by filter name.
    indicators?: Record<string, FilterIndicator[]>;
    optionsUrl: string;
    onChange: (name: string, value: FilterValue | undefined) => void;
    onReset: () => void;
};

// A chip opens its filter, which applies as it changes, and its button removes it. A custom filter's indicator that
// names a field of its form clears that field alone, and one that isn't removable has no button.
export function FilterIndicators({ filters, values, labels, indicators = {}, optionsUrl, onChange, onReset }: Props) {
    const t = useTranslator();
    // The chip whose filter is open, which stays while it is, though the filter keeps nothing yet, or no longer.
    const [open, setOpen] = useState<{ filter: string; chip: number; added: boolean } | null>(null);

    const clearing = (name: string, field?: string | null) => () => {
        if (!field) return onChange(name, undefined);
        const { [field]: _, ...rest } = formFilterRecord(values[name]);
        onChange(name, Object.keys(rest).length ? rest : undefined);
    };
    const said = (filter: Filter): Omit<FilterChip, 'key'>[] => {
        if (values[filter.name] === undefined) return [];
        const own = indicators[filter.name];
        if (own?.length)
            return own.map(({ label, removable, field }) => ({
                label,
                onRemove: removable ? clearing(filter.name, field) : null,
            }));
        const label = indicatorOf(filter, values[filter.name], labels[filter.name] ?? {}, t);
        return [{ label, onRemove: clearing(filter.name) }];
    };

    const chips = filters.flatMap((filter): FilterChip[] => {
        const shown = said(filter).map((chip, place) => ({ ...chip, place }));
        const opened = open?.filter === filter.name ? open : null;
        if (opened && opened.chip >= shown.length) shown.push({ label: filter.label, place: opened.chip });
        return shown.map(({ place, ...chip }) => {
            return {
                ...chip,
                key: `${filter.name}-${place}`,
                editor: isOnOff(filter) ? undefined : (
                    <QuickFilter
                        filter={filter}
                        value={values[filter.name]}
                        onChange={(value) => onChange(filter.name, value)}
                        labels={labels[filter.name] ?? {}}
                        optionsUrl={optionsUrl}
                        label={chip.label}
                        defaultOpen={opened?.added}
                        onOpenChange={(opens) => opens && setOpen({ filter: filter.name, chip: place, added: false })}
                        onOpenChangeComplete={(opened) => !opened && setOpen(null)}
                        trigger={
                            <Button
                                variant="ghost"
                                size="xs"
                                className="relative -ms-1.5 hit-area min-w-0 px-1.5 font-normal"
                            >
                                <span data-filter-chip-label="" className="truncate">
                                    {chip.label}
                                </span>
                            </Button>
                        }
                    />
                ),
            };
        });
    });
    if (!chips.length) return null;

    const addable = filters.filter(
        (filter) =>
            values[filter.name] === undefined &&
            open?.filter !== filter.name &&
            (isBuiltinFilter(filter) || isCustomFilter(filter)),
    );
    const add = (name: string) => {
        if (filters.some((filter) => filter.name === name && isOnOff(filter))) onChange(name, '1');
        else setOpen({ filter: name, chip: 0, added: true });
    };
    return (
        <FilterChips chips={chips}>
            {addable.length > 0 && (
                <AddFilterMenu
                    filters={addable}
                    onAdd={add}
                    movesFocus
                    trigger={<Button variant="ghost" size="xs" className="relative hit-area text-muted-foreground" />}
                >
                    <PlusIcon aria-hidden="true" />
                </AddFilterMenu>
            )}
            <Button variant="link" size="sm" className="h-6 px-1 text-primary-text link-underline" onClick={onReset}>
                {t('table.filters.reset')}
            </Button>
        </FilterChips>
    );
}
