import { sameJson, type Filter, type FilterValue } from '@halogenhq/core';
import { isListed, listedOptions } from '@halogenhq/core/filters';
import { useRef, useState } from 'react';
import { FilterSelect, type FilterPopup } from '@/components/filters/filter-select';
import { FiltersForm } from '@/components/filters/table-filters';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

type Props = FilterPopup & {
    filter: Filter;
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    labels: Record<string, string>;
    optionsUrl: string;
};

// One filter behind a button of its own, which applies as it changes: a short list opens by itself, and any other
// control in a popover, or in a bottom sheet on a phone.
export function QuickFilter({ filter, value, onChange, labels, optionsUrl, ...popup }: Props) {
    const t = useTranslator();
    // What the list was last asked for, which its answer brings back.
    const [draft, setDraft] = useState(value);
    const [seen, setSeen] = useState(value);
    if (!sameJson(value, seen)) {
        setSeen(value);
        setDraft(value);
    }
    if (!isListed(filter, t)) return <FilterPopover {...{ filter, value, onChange, labels, optionsUrl }} {...popup} />;
    return (
        <FilterSelect
            filter={filter}
            value={draft}
            onChange={(next) => {
                setDraft(next);
                onChange(next);
            }}
            labels={labels}
            options={listedOptions(filter, t)}
            popup={popup}
        />
    );
}

function FilterPopover({
    filter,
    value,
    onChange,
    labels,
    optionsUrl,
    trigger,
    label,
    defaultOpen = false,
    onOpenChange,
    onOpenChangeComplete,
}: Props) {
    const sheet = useIsBelow('sm');
    const [open, setOpen] = useState(defaultOpen);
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
