import { type Filter, type FilterValue } from '@halogenhq/core';
import { chosenSummary, placeholder, toList, type FilterOf, type FilterOption } from '@halogenhq/core/filters';
import { CheckIcon } from 'lucide-react';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';

export type FilterProps<F extends Filter = Filter> = {
    filter: F;
    // `undefined` when the table isn't filtered by it.
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    // By value, with those of the related records that the filter has chosen.
    labels: Record<string, string>;
    // A relationship filter searches its options under the resource's URL.
    optionsUrl: string;
    // The label above the control names it.
    labelId: string;
};

// The checkbox at the option's start takes the place of the check at its end.
export const CHECKBOX_ITEM =
    'ps-2 pe-2 [&>[data-slot=combobox-item-indicator]]:hidden [&>[data-slot=select-item-indicator]]:hidden';

export function CheckboxMark() {
    return (
        <span
            aria-hidden="true"
            className="flex size-4 shrink-0 items-center justify-center rounded-sm border border-input bg-transparent text-primary-foreground in-data-[selected]:border-primary in-data-[selected]:bg-primary"
        >
            <CheckIcon className="hidden size-3.5 in-data-[selected]:block" />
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
}: FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter' | 'SelectFilter'>> & { options: FilterOption[] }) {
    const t = useTranslator();
    const all = placeholder(filter, t);
    // UI SDK marks a placeholder only when nothing is selected, and the choice that doesn't filter is selected, so the
    // trigger takes the placeholder's tone itself while the table isn't filtered by it.
    const trigger = (
        <SelectTrigger
            aria-labelledby={labelId}
            className={cn(
                'w-full data-[size=default]:h-control',
                fieldSurface,
                value === undefined && 'text-muted-foreground',
            )}
        >
            <SelectValue>
                {() => <span className="truncate">{chosenSummary(filter, value, labels, t)}</span>}
            </SelectValue>
        </SelectTrigger>
    );

    if (filter.component === 'SelectFilter' && filter.multiple === true)
        return (
            <Select
                multiple
                items={options}
                placeholder={all}
                value={toList(value)}
                onValueChange={(next) => onChange(next.length ? next : undefined)}
            >
                {trigger}
                <SelectContent>
                    {options.map((option) => (
                        <SelectItem key={option.value} value={option.value} className={CHECKBOX_ITEM}>
                            <CheckboxMark />
                            {option.label}
                        </SelectItem>
                    ))}
                </SelectContent>
            </Select>
        );

    const items = [{ value: '', label: all }, ...options];
    return (
        <Select
            items={items}
            placeholder={all}
            value={typeof value === 'string' ? value : ''}
            onValueChange={(next) => onChange(next || undefined)}
        >
            {trigger}
            <SelectContent>
                {items.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                        {item.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}
