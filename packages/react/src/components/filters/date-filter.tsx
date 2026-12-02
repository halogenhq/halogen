import type { FilterProps } from '@/components/filters/filter-select';
import { Input } from '@/components/ui/input';
import { useTranslator } from '@/lib/i18n';

/**
 * A range of days, from one, until another, or both: `filter[name]` is `from..until`, either of which may be empty,
 * and absent without either.
 */
export function DateFilter({ filter, value, onChange }: FilterProps) {
    const t = useTranslator();
    const [from, until] = dateRange(value);
    const change = (next: [string, string]) => onChange(next[0] || next[1] ? `${next[0]}..${next[1]}` : undefined);

    return (
        <fieldset className="flex flex-wrap items-center gap-2">
            <legend className="sr-only">{filter.label}</legend>
            <span aria-hidden className="text-sm text-muted-foreground">
                {filter.label}
            </span>
            <Input
                type="date"
                value={from}
                max={until || undefined}
                onChange={(event) => change([event.target.value, until])}
                aria-label={t('table.filters.date.from')}
                className="w-40"
            />
            <span aria-hidden className="text-muted-foreground">
                –
            </span>
            <Input
                type="date"
                value={until}
                min={from || undefined}
                onChange={(event) => change([from, event.target.value])}
                aria-label={t('table.filters.date.until')}
                className="w-40"
            />
        </fieldset>
    );
}

/** The days of a date filter's value, `from..until`, each empty when the range leaves it open. */
export function dateRange(value: unknown): [string, string] {
    if (typeof value !== 'string') return ['', ''];
    const [from = '', until = ''] = value.split('..');
    return [from, until];
}
