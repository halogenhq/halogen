/** @module @internal */

import { isBuiltinFilterName } from './components';
import { isObject, sameJson } from './json';
import { dateEnds, namedRange, RANGE_LABELS } from './date-filter';
import type { Translator } from './i18n';
import { resolveUrl } from './url';
import { isBlankText } from './whitespace';
import { requestJson } from './writes';
import type {
    BuiltinFilter,
    CustomFilter,
    Filter,
    FilterForm,
    FilterValue,
    FiltersFormComponent,
    FiltersLayout,
    Form,
    OptionLabels,
    SelectFilter,
    Table,
    Width,
} from './contract.gen';

export type FilterOf<C extends BuiltinFilter['component']> = Extract<BuiltinFilter, { component: C }>;

export function isBuiltinFilter(filter: Filter): filter is BuiltinFilter {
    return isBuiltinFilterName(filter.component);
}

// A component of the host's asset module renders a custom filter's control.
export function isCustomFilter(filter: Filter): filter is CustomFilter {
    return !isBuiltinFilter(filter) && filter.custom === 'filter';
}

export type FormQueryFilter = FilterOf<'QueryFilter'> & { form: Form };

export function hasFilterForm(filter: FilterOf<'QueryFilter'>): filter is FormQueryFilter {
    return filter.form !== undefined;
}

// A live list waits for the user to stop writing a rule or a form's field.
export function isWritten(filter: Filter): boolean {
    if (!isBuiltinFilter(filter)) return false;
    return filter.component === 'QueryBuilder' || (filter.component === 'QueryFilter' && hasFilterForm(filter));
}

export type FilterOption = { value: string; label: string };

// Keeps the records without a value.
export const EMPTY_OPTION = '__empty';

// The most options that a select filter lists without a search field above them.
const SEARCH_THRESHOLD = 7;

// A longer list renders the rows in view alone.
export const VIRTUALIZE_THRESHOLD = 100;

export function opensFilters(layout: FiltersLayout): boolean {
    return layout === 'dropdown' || layout === 'modal';
}

// The size of the list's container from which the filters sit beside the records. Below it they go behind the Filters
// trigger, so that the records start above the fold in a narrow region. A dropdown or a modal is behind the trigger at
// every size.
export function besideFrom(layout: FiltersLayout): '3xl' | '4xl' | null {
    if (opensFilters(layout)) return null;
    return sidebarSide(layout) ? '4xl' : '3xl';
}

export function sidebarSide(layout: FiltersLayout): 'start' | 'end' | null {
    if (layout.startsWith('before')) return 'start';
    return layout.startsWith('after') ? 'end' : null;
}

export function isCollapsible(layout: FiltersLayout): boolean {
    return COLLAPSIBLE_LAYOUTS.includes(layout);
}

const COLLAPSIBLE_LAYOUTS: FiltersLayout[] = [
    'aboveContentCollapsible',
    'beforeContentCollapsible',
    'afterContentCollapsible',
];

// Filters behind a button wait for Apply by default, which runs one list query for every change, while the filters
// beside the list apply as they change.
export function defersFilters(table: Pick<Table, 'deferFilters'>, layout: FiltersLayout): boolean {
    return table.deferFilters ?? opensFilters(layout);
}

// The filters that the table shows as buttons of their own beside its search, which a layout that stands beside the
// list shows already.
export function promotedFilters(table: Pick<Table, 'filters' | 'filtersLayout'>): Filter[] {
    return opensFilters(table.filtersLayout) ? table.filters.filter((filter) => filter.promoted === true) : [];
}

// More promoted filters than these squeeze the search, so they take a line of their own under it.
export const PROMOTED_BESIDE_SEARCH = 3;

// The list's region width from which every filter shows without the button that opens them all.
export function filtersInlineFrom(
    table: Pick<Table, 'filters' | 'filtersLayout'>,
    beside: '3xl' | '4xl' | null,
): '3xl' | '4xl' | null {
    return beside ?? (promotedFilters(table).length === table.filters.length ? '3xl' : null);
}

function isAlwaysOn(filter: Filter): boolean {
    return filter.alwaysOn === true;
}

// Once one filter is always on, the rest show only while they filter the list or after the user added them from the
// "Add filter" menu.
export function shownFilters(filters: Filter[], values: Record<string, FilterValue>, added: string[]): Filter[] {
    if (!filters.some(isAlwaysOn)) return filters;
    return filters.filter(
        (filter) => isAlwaysOn(filter) || values[filter.name] !== undefined || added.includes(filter.name),
    );
}

export function changedFilters(applied: Record<string, FilterValue>, draft: Record<string, FilterValue>): number {
    const names = new Set([...Object.keys(applied), ...Object.keys(draft)]);
    return [...names].filter((name) => !sameJson(applied[name], draft[name])).length;
}

// `part` is `null` for the filters that no part names.
type FiltersFormPart = { part: FiltersFormComponent | null; filters: Filter[] };

// The filters that no part names come last, in the table's order. A part without a filter to show is left out.
export function filtersFormParts(filters: Filter[], schema: FiltersFormComponent[] | undefined): FiltersFormPart[] {
    const named = new Set<string>();
    const parts = (schema ?? []).flatMap((part): FiltersFormPart[] => {
        part.filters.forEach((name) => named.add(name));
        const laid = part.filters.flatMap((name) => filters.filter((filter) => filter.name === name));
        return laid.length ? [{ part, filters: laid }] : [];
    });
    const rest = filters.filter((filter) => !named.has(filter.name));
    return rest.length ? [...parts, { part: null, filters: rest }] : parts;
}

// `filter[name]=value`, a list as `filter[name][]`, and a form's or a query builder's fields by nested keys, as
// `filter[builder][0][constraint]`.
export function filterParams(key: string, value: FilterValue): [string, string][] {
    if (typeof value === 'string') return [[key, value]];
    if (Array.isArray(value)) return value.map((item) => [`${key}[]`, item]);
    return Object.entries(value).flatMap(([field, item]) => filterParams(`${key}[${field}]`, item));
}

// Names the filters that the page's address gives a value and the server didn't keep, as it couldn't read it. A table
// beside others on its page has its `namespace`.
export function unreadFilters(
    { filters, kept, namespace }: { filters: Filter[]; kept: Record<string, FilterValue>; namespace?: string },
    address: string,
    t: Translator,
    locale?: string,
): string | null {
    const prefix = namespace === undefined ? 'filter' : `${namespace}[filter]`;
    const given = [...resolveUrl(address).searchParams].filter(([, value]) => !isBlankText(value));
    const labels = filters
        .filter(
            ({ name }) =>
                kept[name] === undefined && given.some(([key]) => `${key}[`.startsWith(`${prefix}[${name}][`)),
        )
        .map(({ label }) => label);
    if (!labels.length) return null;
    return t('table.filters.unread', { count: labels.length, filters: new Intl.ListFormat(locale).format(labels) });
}

// The label of the choice that doesn't filter.
export function placeholder(filter: Filter, t: Translator): string {
    if (!isBuiltinFilter(filter)) return t('table.filters.all');
    switch (filter.component) {
        case 'TrashedFilter':
            return t('table.filters.trashed.without');
        case 'TernaryFilter':
        case 'SelectFilter':
            return filter.placeholder ?? t('table.filters.all');
        default:
            return t('table.filters.all');
    }
}

// Numbers and booleans go as their text, as the query string carries them. `undefined` when no field holds a value, so
// that the filter doesn't filter.
export function formFilterValue(values: Record<string, unknown>): FilterValue | undefined {
    const text = (value: unknown): FilterValue | undefined => {
        if (value === null || value === undefined || value === '') return undefined;
        if (typeof value === 'string') return value;
        if (typeof value === 'number' || typeof value === 'boolean') return String(value);
        if (Array.isArray(value)) {
            const items = value.map(text).filter((item): item is string => typeof item === 'string');
            return items.length ? items : undefined;
        }
        if (isObject(value)) return formFilterValue(value);
        return undefined;
    };
    const fields = Object.entries(values).flatMap(([name, value]) => {
        const field = text(value);
        return field === undefined ? [] : [[name, field] as const];
    });
    return fields.length ? Object.fromEntries(fields) : undefined;
}

export function formFilterRecord(value: FilterValue | undefined): Record<string, FilterValue> {
    return isObject(value) ? value : {};
}

// What a filter's form starts with for `value`: each field as the server decoded it, in `form`, while its text is the one
// that the list `applied`, and its text otherwise.
export function formFilterState(
    value: FilterValue | undefined,
    applied: FilterValue | undefined,
    form: FilterForm | undefined,
): { record: Record<string, unknown>; optionLabels: OptionLabels } {
    const texts = formFilterRecord(value);
    const read = formFilterRecord(applied);
    const isDecoded = (field: string) =>
        form !== undefined && Object.hasOwn(form.values, field) && sameJson(texts[field], read[field]);
    return {
        record: Object.fromEntries(
            Object.entries(texts).map(([field, text]) => [field, isDecoded(field) ? form?.values[field] : text]),
        ),
        optionLabels: Object.fromEntries(
            Object.entries(form?.optionLabels ?? {}).filter(([path]) => isDecoded(path.split('.')[0])),
        ),
    };
}

// A form's fields aren't a list.
export function toList(value: FilterValue | undefined): string[] {
    if (value === undefined) return [];
    if (typeof value === 'string') return [value];
    return Array.isArray(value) ? value : [];
}

// The page doesn't carry the options of such a filter, or only the first choices of a `searchable` relationship's.
export function searchesServer(filter: SelectFilter): boolean {
    if (filter.searchResults === true) return true;
    return filter.relationship !== undefined && (filter.options === undefined || filter.searchable === true);
}

// The choice that keeps the records without a value comes first.
export function selectOptions(filter: SelectFilter, t: Translator): FilterOption[] {
    const empty =
        filter.emptyOption === true
            ? [{ value: EMPTY_OPTION, label: filter.emptyOptionLabel ?? t('table.filters.none') }]
            : [];
    const options = Object.entries(filter.options ?? {}).map(([value, label]) => ({ value, label }));
    return [...empty, ...options];
}

// Without the choice that doesn't filter.
export function ternaryOptions(filter: FilterOf<'TernaryFilter' | 'TrashedFilter'>, t: Translator): FilterOption[] {
    if (filter.component === 'TrashedFilter') {
        return [
            { value: '1', label: t('table.filters.trashed.with') },
            { value: '0', label: t('table.filters.trashed.only') },
        ];
    }
    return [
        { value: '1', label: filter.trueLabel ?? t('values.true') },
        { value: '0', label: filter.falseLabel ?? t('values.false') },
    ];
}

export function searchesOptions(filter: SelectFilter, options: FilterOption[]): boolean {
    return filter.searchable === true || searchesServer(filter) || options.length > SEARCH_THRESHOLD;
}

// A filter whose control is a list of choices, which a button can open by itself.
export function isListed(filter: Filter): filter is FilterOf<'TernaryFilter' | 'TrashedFilter' | 'SelectFilter'> {
    return isBuiltinFilter(filter) && ['SelectFilter', 'TernaryFilter', 'TrashedFilter'].includes(filter.component);
}

// A condition that a checkbox turns on, with nothing else to choose.
export function isOnOff(filter: Filter): boolean {
    return isBuiltinFilter(filter) && filter.component === 'QueryFilter' && filter.form === undefined;
}

// The one value's label, or how many are chosen.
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

// Such as "Status: Draft, Published" or "Created from 2026-01-01".
export function indicatorOf(filter: Filter, value: FilterValue, labels: Record<string, string>, t: Translator): string {
    if (isBuiltinFilter(filter)) {
        switch (filter.component) {
            case 'QueryFilter':
            case 'QueryBuilder':
                return filter.label;
            case 'DateFilter': {
                const named = namedRange(value);
                if (named) return t('table.filters.indicator', { label: filter.label, value: t(RANGE_LABELS[named]) });
                const [from, until] = dateEnds(value).map((end) => end.replace('T', ' '));
                if (from && until) return t('table.filters.date.range_indicator', { label: filter.label, from, until });
                if (from) return t('table.filters.date.from_indicator', { label: filter.label, from });
                return t('table.filters.date.until_indicator', { label: filter.label, until });
            }
        }
    }
    const shown = toList(value).map((key) => labels[key] ?? key);
    return t('table.filters.indicator', { label: filter.label, value: shown.join(', ') || placeholder(filter, t) });
}

// By filter name, then by value.
export type FilterLabels = Record<string, Record<string, string>>;

type FilterLabelsOptions = {
    filters: Filter[];
    values: Record<string, FilterValue>;
    // The list's URL, under which `filters/{name}/options` answers the labels of a filter's chosen records.
    optionsUrl: string;
    t: Translator;
};

type FilterLabelsSession = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => FilterLabels;
    // A renderer sets them after each of its renders.
    setOptions: (options: FilterLabelsOptions) => void;
    // Once the filters show, until the function that it returns runs.
    start: () => () => void;
};

// The labels of the filters' values, which their controls and indicators show. The page carries an option's label, and
// the filter's options endpoint gives those of the related records that a filter searching the server has chosen. A
// label that can't be loaded shows its value.
export function createFilterLabels(initial: FilterLabelsOptions): FilterLabelsSession {
    const listeners = new Set<() => void>();
    let options = initial;
    let loaded: FilterLabels = {};
    let snapshot = labelsOf(options, loaded);
    // What the last reads asked for, which a change of the values or the URL replaces.
    let asked = '';
    let reads: AbortController | undefined;
    let started = false;

    const show = () => {
        snapshot = labelsOf(options, loaded);
        listeners.forEach((listener) => listener());
    };
    const load = () => {
        const { filters, values, optionsUrl } = options;
        const missing = missingLabels(filters, values, snapshot);
        const next = JSON.stringify([optionsUrl, missing]);
        if (next === asked) return;
        asked = next;
        reads?.abort();
        const { signal } = (reads = new AbortController());
        for (const [name, keys] of Object.entries(missing)) {
            requestJson<FilterOption[]>({
                method: 'get',
                url: `${optionsUrl}/filters/${encodeURIComponent(name)}/options`,
                params: { values: keys },
                signal,
            })
                .then((found) => {
                    loaded = { ...loaded, [name]: { ...loaded[name], ...Object.fromEntries(found.map(toEntry)) } };
                    show();
                })
                .catch(() => {});
        }
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        setOptions: (next) => {
            const previous = options;
            options = next;
            if (next.filters !== previous.filters || next.t !== previous.t) show();
            if (started) load();
        },
        start: () => {
            started = true;
            load();
            return () => {
                started = false;
                asked = '';
                reads?.abort();
            };
        },
    };
}

function labelsOf({ filters, t }: FilterLabelsOptions, loaded: FilterLabels): FilterLabels {
    return Object.fromEntries(
        filters.map((filter) => [
            filter.name,
            { ...loaded[filter.name], ...Object.fromEntries(labelledOptions(filter, t).map(toEntry)) },
        ]),
    );
}

// The values of each filter searching the server that have no label yet.
function missingLabels(
    filters: Filter[],
    values: Record<string, FilterValue>,
    labels: FilterLabels,
): Record<string, string[]> {
    const missing: Record<string, string[]> = {};
    for (const filter of filters) {
        if (!isBuiltinFilter(filter) || filter.component !== 'SelectFilter' || !searchesServer(filter)) continue;
        const unknown = toList(values[filter.name]).filter((value) => !(value in labels[filter.name]));
        if (unknown.length) missing[filter.name] = unknown;
    }
    return missing;
}

// Of a ternary, trashed or select filter.
function labelledOptions(filter: Filter, t: Translator): FilterOption[] {
    if (!isBuiltinFilter(filter)) return [];
    switch (filter.component) {
        case 'TernaryFilter': {
            // A screen's query holds JSON's `true` and `false`, which the server reads as `1` and `0`.
            const [yes, no] = ternaryOptions(filter, t);
            return [yes, no, { ...yes, value: 'true' }, { ...no, value: 'false' }];
        }
        case 'TrashedFilter':
            return ternaryOptions(filter, t);
        case 'SelectFilter':
            return selectOptions(filter, t);
        default:
            return [];
    }
}

function toEntry(option: FilterOption): [string, string] {
    return [option.value, option.label];
}

export const DROPDOWN_WIDTHS: Record<Width, string> = {
    sm: 'w-sm',
    md: 'w-md',
    lg: 'w-lg',
    xl: 'w-xl',
    '2xl': 'w-2xl',
    '3xl': 'w-3xl',
    '4xl': 'w-4xl',
    '5xl': 'w-5xl',
    '6xl': 'w-6xl',
    '7xl': 'w-7xl',
    full: 'w-(--available-width)',
};
