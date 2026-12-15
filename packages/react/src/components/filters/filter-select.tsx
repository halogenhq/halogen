import { type Filter, type FilterValue } from '@halogenhq/core';
import { chosenSummary, placeholder, toList, type FilterOf, type FilterOption } from '@halogenhq/core/filters';
import { CheckIcon } from 'lucide-react';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';

export type FilterProps<F extends Filter = Filter> = {
    filter: F;
    /**
     * The filter's `filter[name]` value, its `filter[name][]` values, or `undefined` when the table isn't filtered by
     * it.
     */
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
    /** The labels of the filter's values, by value: its options', and those of the related records it has chosen. */
    labels: Record<string, string>;
    /** The URL of the resource, under which a relationship filter searches its options. */
    optionsUrl: string;
    /** The `id` of the filter's label above its control, which names the control. */
    labelId: string;
};

/** The classes of an option of a `multiple` filter, whose checkbox at its start takes the place of the check at its end. */
export const CHECKBOX_ITEM =
    'ps-2 pe-2 [&>[data-slot=combobox-item-indicator]]:hidden [&>[data-slot=select-item-indicator]]:hidden';

/** The checkbox of an option of a `multiple` filter, checked while its option is selected. */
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

/**
 * A select over a filter's few options, named by the filter's label above it, with a first choice that doesn't filter.
 * A `multiple` one chooses several with a checkbox each, and its trigger shows the one chosen or how many; choosing
 * none doesn't filter.
 */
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
