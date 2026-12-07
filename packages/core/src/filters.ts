import type { Translator } from './i18n';
import type { Filter, FilterValue, FiltersLayout } from './schema.gen';

/** A choice of a select or ternary filter. */
export type FilterOption = { value: string; label: string };

/** The value of the choice that keeps the records without a value, as the server names it. */
export const EMPTY_OPTION = '__empty';

/** The most options a select filter lists without a search field above them. */
export const SEARCH_THRESHOLD = 7;

/** The most options a filter's list renders at once; a longer one renders the rows in view. */
export const VIRTUALIZE_THRESHOLD = 100;

/** The most filters that show above the table without a layout; more show in a dropdown. */
export const MAX_INLINE_FILTERS = 3;

/** Whether a table's filters show in a dropdown behind a Filters button rather than above the table. */
export function inDropdown(filters: Filter[], layout: FiltersLayout | null | undefined): boolean {
    return layout === 'dropdown' || (!layout && filters.length > MAX_INLINE_FILTERS);
}

/** A filter prop that the server sends as a string, such as `placeholder`. */
export function stringProp(filter: Filter, key: string): string | undefined {
    const value = filter[key];
    return typeof value === 'string' ? value : undefined;
}

/** The label of a filter's choice that doesn't filter: its `placeholder`, or "All". */
export function placeholder(filter: Filter, t: Translator): string {
    return stringProp(filter, 'placeholder') ?? t('table.filters.all');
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
export function searchesServer(filter: Filter): boolean {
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

/** A ternary filter's choices but the one that doesn't filter. */
export function ternaryOptions(filter: Filter, t: Translator): FilterOption[] {
    return [
        { value: '1', label: stringProp(filter, 'trueLabel') ?? t('values.true') },
        { value: '0', label: stringProp(filter, 'falseLabel') ?? t('values.false') },
    ];
}

/**
 * Whether a select filter searches its options in a field above them: a `searchable` one, a relationship filter that
 * searches the server, and one with more than `SEARCH_THRESHOLD` options.
 */
export function searchesOptions(filter: Filter, options: FilterOption[]): boolean {
    return filter.searchable === true || searchesServer(filter) || options.length > SEARCH_THRESHOLD;
}

/**
 * What a select filter's trigger shows of its chosen values: the one value's label, how many are chosen, or with none,
 * the choice that doesn't filter.
 */
export function chosenSummary(
    filter: Filter,
    value: FilterValue | undefined,
    labels: Record<string, string>,
    t: Translator,
): string {
    const chosen = toList(value);
    if (chosen.length === 0) return placeholder(filter, t);
    if (chosen.length === 1) return labels[chosen[0]] ?? chosen[0];
    return t('table.filters.selected', { count: chosen.length });
}

/** The ends of a date filter's value, `from..until`, each empty when the range leaves it open. */
export function dateRange(value: FilterValue | undefined): [string, string] {
    if (typeof value !== 'string') return ['', ''];
    const [from = '', until = ''] = value.split('..');
    return [from, until];
}

/** A date filter's value for its ends, `from..until`, or `undefined` when both are open. */
export function toDateRange(from: string, until: string): FilterValue | undefined {
    return from || until ? `${from}..${until}` : undefined;
}

/** An end of a date filter's range, `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM`, as its day and its time, `null` without one. */
export function splitEnd(end: string): { date: string | null; time: string | null } {
    if (!end) return { date: null, time: null };
    const [date, time] = end.split('T');
    return { date: date || null, time: time ? time.slice(0, 5) : null };
}

/** An end of a date filter's range from its day and time: the day alone without a time, and empty without a day. */
export function joinEnd(date: string | null, time: string | null): string {
    if (!date) return '';
    return time ? `${date}T${time.slice(0, 5)}` : date;
}

/** A date filter's preset ranges, by the catalog's names. */
export const DATE_PRESETS = [
    'today',
    'yesterday',
    'last_7_days',
    'last_30_days',
    'this_month',
    'last_month',
    'this_year',
] as const;

export type DatePreset = (typeof DATE_PRESETS)[number];

/** Today's date, `YYYY-MM-DD`, in `timeZone`, as the panel shows dates. */
export function todayIn(timeZone: string, now: Date = new Date()): string {
    const parts = new Intl.DateTimeFormat('en-US', {
        timeZone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    }).formatToParts(now);
    const part = (type: Intl.DateTimeFormatPartTypes) => parts.find((piece) => piece.type === type)?.value ?? '';
    return `${part('year')}-${part('month')}-${part('day')}`;
}

/** The days, `[from, until]`, that `preset` names when today is `today`, a `YYYY-MM-DD` date. */
export function presetRange(preset: DatePreset, today: string): [string, string] {
    const [year, month, day] = today.split('-').map(Number);
    const date = (y: number, m: number, d: number) => new Date(Date.UTC(y, m - 1, d)).toISOString().slice(0, 10);
    switch (preset) {
        case 'today':
            return [today, today];
        case 'yesterday': {
            const yesterday = date(year, month, day - 1);
            return [yesterday, yesterday];
        }
        case 'last_7_days':
            return [date(year, month, day - 6), today];
        case 'last_30_days':
            return [date(year, month, day - 29), today];
        case 'this_month':
            return [date(year, month, 1), today];
        case 'last_month':
            return [date(year, month - 1, 1), date(year, month, 0)];
        case 'this_year':
            return [date(year, 1, 1), today];
    }
}

/** What a filter's chip says it keeps, such as "Status: Draft, Published" or "Created from 2026-01-01". */
export function indicatorOf(filter: Filter, value: FilterValue, labels: Record<string, string>, t: Translator): string {
    switch (filter.component) {
        case 'QueryFilter':
            return filter.label;
        case 'DateFilter': {
            const [from, until] = dateRange(value).map((end) => end.replace('T', ' '));
            if (from && until) return t('table.filters.date.range_indicator', { label: filter.label, from, until });
            if (from) return t('table.filters.date.from_indicator', { label: filter.label, from });
            return t('table.filters.date.until_indicator', { label: filter.label, until });
        }
        default: {
            const shown = toList(value).map((key) => labels[key] ?? key);
            return t('table.filters.indicator', {
                label: filter.label,
                value: shown.join(', ') || placeholder(filter, t),
            });
        }
    }
}
