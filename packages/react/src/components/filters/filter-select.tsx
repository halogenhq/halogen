import { type Filter, type FilterForm, type FilterValue } from '@halogenhq/core';
import { chosenSummary, placeholder, toList, type FilterOf, type FilterOption } from '@halogenhq/core/filters';
import { SelectTrigger as BareTrigger } from '@ui-sdk/react/select';
import { CheckIcon } from 'lucide-react';
import type { ReactElement } from 'react';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export type FilterProps<F extends Filter = Filter> = {
    filter: F;
    // `undefined` when the table isn't filtered by it.
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    // What the list filters by, and what the filter's form holds of it.
    applied?: FilterValue;
    form?: FilterForm;
    // By value, with those of the related records that the filter has chosen.
    labels: Record<string, string>;
    // A relationship filter searches its options under the resource's URL.
    optionsUrl: string;
    // The label above the control names it, unless `popup` does.
    labelId?: string;
    popup?: FilterPopup;
};

// In place of the select's own trigger, a button that says what the filter keeps, such as "Stage: Draft".
export type FilterPopup = {
    trigger: ReactElement;
    label: string;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    onOpenChangeComplete?: (open: boolean) => void;
};

// The checkbox at the option's start takes the place of the check at its end.
export const CHECKBOX_ITEM = 'ps-2 pe-2 [&>.absolute]:hidden!';

// The option's own state, since the list may show inside a selected tab's panel.
export function CheckboxMark() {
    return (
        <span
            aria-hidden="true"
            className="flex size-4 shrink-0 items-center justify-center rounded-sm border border-control bg-transparent in-[[role=option][data-selected]]:border-primary in-[[role=option][data-selected]]:bg-primary"
        >
            {/* A highlighted option gives all that it holds its own text colour. */}
            <CheckIcon className="hidden size-3.5 stroke-primary-foreground in-[[role=option][data-selected]]:block" />
        </span>
    );
}

// The first choice doesn't filter, and neither does a `multiple` filter without a choice.
export function FilterSelect({
    filter,
    value,
    onChange,
    labels,
    labelId,
    options,
    popup,
}: Omit<FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter' | 'SelectFilter'>>, 'optionsUrl'> & {
    options: FilterOption[];
}) {
    const t = useTranslator();
    const all = placeholder(filter, t);
    // UI SDK marks a placeholder only when nothing is selected, and the choice that doesn't filter is selected, so the
    // trigger takes the placeholder's tone itself while the table isn't filtered by it.
    const trigger = popup ? (
        <BareTrigger aria-label={popup.label} render={popup.trigger} />
    ) : (
        <SelectTrigger
            aria-labelledby={labelId}
            className={cn('w-full', value === undefined && 'text-muted-foreground')}
        >
            <SelectValue>
                {() => <span className="truncate">{chosenSummary(filter, value, labels, t)}</span>}
            </SelectValue>
        </SelectTrigger>
    );

    const opening = popup && {
        defaultOpen: popup.defaultOpen,
        onOpenChange: popup.onOpenChange,
        onOpenChangeComplete: popup.onOpenChangeComplete,
    };
    // As wide as its options rather than a small button.
    const place = popup && ({ align: 'start', alignItemWithTrigger: false } as const);

    if (filter.component === 'SelectFilter' && filter.multiple === true)
        return (
            <Select
                {...opening}
                multiple
                items={options}
                placeholder={all}
                value={toList(value)}
                onValueChange={(next) => onChange(next.length ? next : undefined)}
            >
                {trigger}
                <SelectContent {...place} className={popup && 'w-auto min-w-48'}>
                    <SelectGroup>
                        {options.map((option) => (
                            <SelectItem key={option.value} value={option.value} className={CHECKBOX_ITEM}>
                                <CheckboxMark />
                                {option.label}
                            </SelectItem>
                        ))}
                    </SelectGroup>
                </SelectContent>
            </Select>
        );

    const items = [{ value: '', label: all }, ...options];
    return (
        <Select
            {...opening}
            items={items}
            placeholder={all}
            value={typeof value === 'string' ? value : ''}
            onValueChange={(next) => onChange(next || undefined)}
        >
            {trigger}
            <SelectContent {...place} className={popup && 'w-auto min-w-48'}>
                <SelectGroup>
                    {items.map((item) => (
                        <SelectItem key={item.value} value={item.value}>
                            {item.label}
                        </SelectItem>
                    ))}
                </SelectGroup>
            </SelectContent>
        </Select>
    );
}
