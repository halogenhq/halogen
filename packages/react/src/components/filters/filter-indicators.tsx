import type { Filter, FilterForm, FilterIndicator, FilterValue } from '@halogenhq/core';
import {
    formFilterRecord,
    indicatorOf,
    isBuiltinFilter,
    isCustomFilter,
    isOnOff,
    type FilterLabels,
} from '@halogenhq/core/filters';
import { focusList } from '@halogenhq/core/table';
import { useRef, useState } from 'react';
import { flushSync } from 'react-dom';
import { AddFilterMenu } from '@/components/filters/add-filter-menu';
import { FilterChips, type FilterChip } from '@/components/patterns/filter-button';
import { Button } from '@/components/patterns/button';
import { Suspense } from '@/components/suspense';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';

// The filter behind a chip, which shows only on some visits.
const QuickFilter = lazyExport(() => import('@/components/filters/quick-filter'), 'QuickFilter');

type Props = {
    filters: Filter[];
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    // What the filters' forms hold, by filter name.
    forms?: Record<string, FilterForm>;
    // The chips that the server gives a custom filter's input, by filter name.
    indicators?: Record<string, FilterIndicator[]>;
    // The filters that say so beside the search already, where the list has room for them.
    promoted?: Filter[];
    optionsUrl: string;
    onChange: (name: string, value: FilterValue | undefined) => void;
    onReset: () => void;
};

// A chip opens its filter, which applies as it changes, and its button removes it. A custom filter's indicator that
// names a field of its form clears that field alone, and one that isn't removable has no button.
export function FilterIndicators({
    filters,
    values,
    labels,
    forms,
    indicators = {},
    promoted = [],
    optionsUrl,
    onChange,
    onReset,
}: Props) {
    const t = useTranslator();
    // The chip whose filter is open, which stays while it is, though the filter keeps nothing yet, or no longer.
    const [open, setOpen] = useState<{ filter: string; chip: number; added: boolean } | null>(null);
    // The filter whose first value is on its way to the list, whose chip waits for it.
    const [sent, setSent] = useState<string | null>(null);
    if (sent !== null && values[sent] !== undefined) setSent(null);
    const addButton = useRef<HTMLButtonElement>(null);
    // A chip that leaves as its filter closes gives the focus to the button that added it.
    const close = (filter: string) => {
        flushSync(() => setOpen(null));
        if (values[filter] === undefined && sent !== filter) addButton.current?.focus();
    };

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

    // A filter whose chips say more than its button does keeps them.
    const isShownAbove = (filter: Filter) => promoted.includes(filter) && !indicators[filter.name]?.length;

    const chips = filters.flatMap((filter): FilterChip[] => {
        const shown = said(filter).map((chip, place) => ({ ...chip, place }));
        const opened = open?.filter === filter.name ? open : null;
        const held = opened?.chip ?? (sent === filter.name ? 0 : -1);
        if (held >= shown.length) shown.push({ label: filter.label, place: held });
        return shown.map(({ place, ...chip }) => {
            const trigger = (disabled = false) => (
                <Button
                    variant="ghost"
                    size="xs"
                    className="-ms-1.5 min-w-0 px-1.5 font-normal"
                    disabled={disabled || undefined}
                >
                    <span className="truncate">{chip.label}</span>
                </Button>
            );
            return {
                ...chip,
                key: `${filter.name}-${place}`,
                className: isShownAbove(filter) ? '@3xl/list:hidden' : undefined,
                editor: isOnOff(filter) ? undefined : (
                    <Suspense fallback={trigger(true)}>
                        <QuickFilter
                            filter={filter}
                            value={values[filter.name]}
                            onChange={(value) => {
                                setSent(value !== undefined && values[filter.name] === undefined ? filter.name : null);
                                onChange(filter.name, value);
                            }}
                            labels={labels[filter.name] ?? {}}
                            form={forms?.[filter.name]}
                            optionsUrl={optionsUrl}
                            label={chip.label}
                            defaultOpen={opened?.added}
                            onOpenChange={(opens) =>
                                opens && setOpen({ filter: filter.name, chip: place, added: false })
                            }
                            onOpenChangeComplete={(opens) => !opens && close(filter.name)}
                            trigger={trigger()}
                        />
                    </Suspense>
                ),
            };
        });
    });
    if (!chips.length) return null;

    const addable = filters.filter(
        (filter) =>
            values[filter.name] === undefined &&
            open?.filter !== filter.name &&
            sent !== filter.name &&
            (isBuiltinFilter(filter) || isCustomFilter(filter)),
    );
    const add = (name: string) => {
        if (filters.some((filter) => filter.name === name && isOnOff(filter))) onChange(name, '1');
        else setOpen({ filter: name, chip: 0, added: true });
    };
    return (
        <FilterChips
            chips={chips}
            className={chips.every(({ className }) => className) ? '@3xl/list:hidden' : undefined}
        >
            {addable.length > 0 && (
                <AddFilterMenu
                    filters={addable}
                    onAdd={add}
                    movesFocus={(filter) => !isOnOff(filter)}
                    trigger={
                        <Button
                            variant="ghost"
                            size="xs"
                            className="text-muted-foreground pointer-coarse:h-9"
                            ref={addButton}
                        />
                    }
                />
            )}
            <Button
                variant="link"
                size="sm"
                className="h-6 px-1 pointer-coarse:h-9"
                onClick={(event) => {
                    focusList(event.currentTarget.closest<HTMLElement>('[data-halogen-table]'));
                    onReset();
                }}
            >
                {t('table.filters.reset')}
            </Button>
        </FilterChips>
    );
}
