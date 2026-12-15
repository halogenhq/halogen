import { isObject, sameJson } from './json';
import { dateRange } from './date-filter';
import type { Translator } from './i18n';
import type {
    BuiltinFilter,
    CustomFilter,
    Filter,
    FilterValue,
    FiltersFormComponent,
    FiltersLayout,
    SelectFilter,
    Table,
} from './contract.gen';

export type FilterOf<C extends BuiltinFilter['component']> = Extract<BuiltinFilter, { component: C }>;

// No host's or plugin's filter takes one of these names.
const builtinFilters: Record<BuiltinFilter['component'], true> = {
    TernaryFilter: true,
    TrashedFilter: true,
    SelectFilter: true,
    QueryFilter: true,
    QueryBuilder: true,
    DateFilter: true,
};

export function isBuiltinFilterName(name: string): name is BuiltinFilter['component'] {
    return Object.hasOwn(builtinFilters, name);
}

export function isBuiltinFilter(filter: Filter): filter is BuiltinFilter {
    return isBuiltinFilterName(filter.component);
}

// A component of the host's asset module renders a custom filter's control.
export function isCustomFilter(filter: Filter): filter is CustomFilter {
    return !isBuiltinFilter(filter) && filter.custom === 'filter';
}

export type FilterOption = { value: string; label: string };

// Keeps the records without a value.
export const EMPTY_OPTION = '__empty';

// The most options that a select filter lists without a search field above them.
export const SEARCH_THRESHOLD = 7;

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

export function isAlwaysOn(filter: Filter): boolean {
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
export type FiltersFormPart = { part: FiltersFormComponent | null; filters: Filter[] };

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

// A form's fields aren't a list.
export function toList(value: FilterValue | undefined): string[] {
    if (value === undefined) return [];
    if (typeof value === 'string') return [value];
    return Array.isArray(value) ? value : [];
}

// The page doesn't carry the options of such a filter, or only the first choices of a `searchable` one.
export function searchesServer(filter: SelectFilter): boolean {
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
                const [from, until] = dateRange(value).map((end) => end.replace('T', ' '));
                if (from && until) return t('table.filters.date.range_indicator', { label: filter.label, from, until });
                if (from) return t('table.filters.date.from_indicator', { label: filter.label, from });
                return t('table.filters.date.until_indicator', { label: filter.label, until });
            }
        }
    }
    const shown = toList(value).map((key) => labels[key] ?? key);
    return t('table.filters.indicator', { label: filter.label, value: shown.join(', ') || placeholder(filter, t) });
}
