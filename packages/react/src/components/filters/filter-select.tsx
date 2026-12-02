import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { useTranslator } from '@/lib/i18n';
import type { Filter, FilterValue } from '@/types';

export type FilterProps = {
    filter: Filter;
    /**
     * The filter's `filter[name]` value, its `filter[name][]` values, or `undefined` when the table isn't filtered by
     * it.
     */
    value: FilterValue | undefined;
    onChange: (value: FilterValue | undefined) => void;
};

export type FilterOption = { value: string; label: string };

/** A select over a filter's options, with a first choice that doesn't filter. */
export function FilterSelect({ filter, value, onChange, options }: FilterProps & { options: FilterOption[] }) {
    const t = useTranslator();
    const items = [{ value: '', label: stringProp(filter, 'placeholder') ?? t('table.filters.all') }, ...options];
    const labelOf = (selected: unknown) => items.find((item) => item.value === selected)?.label ?? String(selected);

    return (
        <Select
            items={items}
            value={typeof value === 'string' ? value : ''}
            onValueChange={(next) => onChange((next as string | null) || undefined)}
        >
            <SelectTrigger aria-label={filter.label} className="w-48">
                <SelectValue>
                    {(selected) => t('table.filters.indicator', { label: filter.label, value: labelOf(selected) })}
                </SelectValue>
            </SelectTrigger>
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

/** A filter prop that the server sends as a string, such as `placeholder`. */
export function stringProp(filter: Filter, key: string): string | undefined {
    const value = filter[key];
    return typeof value === 'string' ? value : undefined;
}
