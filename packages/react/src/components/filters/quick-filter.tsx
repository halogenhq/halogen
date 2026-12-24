import { sameJson, type Filter, type FilterForm, type FilterValue } from '@halogenhq/core';
import { isListed } from '@halogenhq/core/filters';
import { useEffect, useRef, useState } from 'react';
import type { FilterPopup } from '@/components/filters/filter-select';
import { SelectFilter } from '@/components/filters/select-filter';
import { FiltersForm } from '@/components/filters/table-filters';
import { TernaryFilter } from '@/components/filters/ternary-filter';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';

type Props = FilterPopup & {
    filter: Filter;
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    labels: Record<string, string>;
    form?: FilterForm;
    optionsUrl: string;
};

// One filter behind a button of its own, which applies as it changes: a list of choices opens by itself, and any other
// control in a popover, or in a bottom sheet on a phone.
export function QuickFilter({ filter, value, onChange, labels, form, optionsUrl, ...popup }: Props) {
    // What the list was last asked for, which its answer brings back.
    const [draft, setDraft] = useState(value);
    const [seen, setSeen] = useState(value);
    if (!sameJson(value, seen)) {
        setSeen(value);
        setDraft(value);
    }
    if (!isListed(filter))
        return <FilterPopover {...{ filter, value, onChange, labels, form, optionsUrl }} {...popup} />;
    const control = {
        value: draft,
        onChange: (next: FilterValue | undefined) => {
            setDraft(next);
            onChange(next);
        },
        labels,
        optionsUrl,
        popup,
    };
    return filter.component === 'SelectFilter' ? (
        <SelectFilter {...control} filter={filter} />
    ) : (
        <TernaryFilter {...control} filter={filter} />
    );
}

function FilterPopover({
    filter,
    value,
    onChange,
    labels,
    form: held,
    optionsUrl,
    trigger,
    label,
    defaultOpen = false,
    onOpenChange,
    onOpenChangeComplete,
}: Props) {
    const sheet = useIsBelow('sm');
    const [open, setOpen] = useState(false);
    // A popover that mounts open leaves the focus where it was, so one that a menu asks for opens after it mounts.
    useEffect(() => setOpen(defaultOpen), [defaultOpen]);
    const form = useRef<HTMLFormElement>(null);
    const show = (next: boolean) => {
        setOpen(next);
        onOpenChange?.(next);
    };
    // What the user wrote last may still wait for its delay, so closing submits it, which closes the popover.
    const change = (next: boolean) => (next || !form.current ? show(next) : form.current.requestSubmit());
    return (
        <Popover
            open={open}
            onOpenChange={change}
            onOpenChangeComplete={onOpenChangeComplete}
            presentation={sheet ? 'sheet' : 'popover'}
        >
            <PopoverTrigger aria-label={label} render={trigger} />
            <PopoverContent
                align="start"
                aria-label={filter.label}
                className={cn(
                    'responsive-dialog @container max-w-(--available-width) p-4',
                    filter.component === 'QueryBuilder' ? 'w-2xl' : 'w-sm',
                )}
            >
                <FiltersForm
                    ref={form}
                    table={{ filters: [filter], filtersFormColumns: { default: 1 } }}
                    layout="dropdown"
                    values={value === undefined ? {} : { [filter.name]: value }}
                    labels={{ [filter.name]: labels }}
                    forms={held && { [filter.name]: held }}
                    optionsUrl={optionsUrl}
                    onApply={(values) => onChange(values[filter.name])}
                    onReset={() => onChange(undefined)}
                    deferred={false}
                    onApplied={() => show(false)}
                />
            </PopoverContent>
        </Popover>
    );
}
