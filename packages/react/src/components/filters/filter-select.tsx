import type { Filter, FilterValue, Translator } from '@halogenhq/core';
import { cn } from 'cn';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';

export type FilterProps = {
    filter: Filter;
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
};

export type FilterOption = { value: string; label: string };

/** The value of the choice that keeps the records without a value, as the server names it. */
export const EMPTY_OPTION = '__empty';

/**
 * A select over a filter's options, with a first choice that doesn't filter. A `multiple` one chooses several, and
 * choosing none doesn't filter.
 */
export function FilterSelect({ filter, value, onChange, options }: FilterProps & { options: FilterOption[] }) {
    const t = useTranslator();
    const all = placeholder(filter, t);
    // UI SDK marks a placeholder only when nothing is selected, and the choice that doesn't filter is selected, so the
    // trigger takes the placeholder's tone itself while the table isn't filtered by it.
    const trigger = (
        <SelectTrigger aria-label={filter.label} className={cn('w-48', value === undefined && 'text-muted-foreground')}>
            <SelectValue>
                {(state) => t('table.filters.indicator', { label: filter.label, value: state.label || all })}
            </SelectValue>
        </SelectTrigger>
    );

    if (filter.multiple === true)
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
                        <SelectItem key={option.value} value={option.value}>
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

/** The label of a filter's choice that doesn't filter: its `placeholder`, or "All". */
export function placeholder(filter: Filter, t: Translator) {
    return stringProp(filter, 'placeholder') ?? t('table.filters.all');
}

/** A filter prop that the server sends as a string, such as `placeholder`. */
export function stringProp(filter: Filter, key: string): string | undefined {
    const value = filter[key];
    return typeof value === 'string' ? value : undefined;
}

/** A filter's value as a list: none, its one value, or its values. */
export function toList(value: FilterValue | undefined): string[] {
    if (value === undefined) return [];
    return Array.isArray(value) ? value : [value];
}

/**
 * Whether a relationship filter searches the related records on the server: one whose options the page doesn't carry,
 * or a `searchable` one, whose preloaded options are only its first choices.
 */
export function searchesServer(filter: Filter) {
    return filter.relationship !== undefined && (filter.options === undefined || filter.searchable === true);
}

/**
 * A select filter's options that the page carries, which the server sends as labels keyed by value, after the choice
 * that keeps the records without a value when the filter has one.
 */
export function selectOptions(filter: Filter, t: Translator): FilterOption[] {
    const empty =
        filter.emptyOption === true
            ? [{ value: EMPTY_OPTION, label: stringProp(filter, 'emptyOptionLabel') ?? t('table.filters.none') }]
            : [];
    const options = filter.options;
    if (!options || typeof options !== 'object' || Array.isArray(options)) return empty;
    return [...empty, ...Object.entries(options).map(([value, label]) => ({ value, label: String(label) }))];
}
