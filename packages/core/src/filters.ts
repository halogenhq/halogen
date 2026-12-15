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

/** The built-in filter whose `component` is `C`, with the props that its `component` types. */
export type FilterOf<C extends BuiltinFilter['component']> = Extract<BuiltinFilter, { component: C }>;

/** The filters that Halogen draws itself, whose names no host's or plugin's filter takes. */
const builtinFilters: Record<BuiltinFilter['component'], true> = {
    TernaryFilter: true,
    TrashedFilter: true,
    SelectFilter: true,
    QueryFilter: true,
    QueryBuilder: true,
    DateFilter: true,
};

/** Whether `name` is one of the filters that Halogen draws itself. */
export function isBuiltinFilterName(name: string): name is BuiltinFilter['component'] {
    return Object.hasOwn(builtinFilters, name);
}

/** Whether `filter` is one that Halogen draws itself, whose props narrow once its `component` is known. */
export function isBuiltinFilter(filter: Filter): filter is BuiltinFilter {
    return isBuiltinFilterName(filter.component);
}

/** A filter whose control a component of the host's asset module renders (`halogen::custom::CustomFilter`). */
export function isCustomFilter(filter: Filter): filter is CustomFilter {
    return !isBuiltinFilter(filter) && filter.custom === 'filter';
}

/** A choice of a select or ternary filter. */
export type FilterOption = { value: string; label: string };

/** The value of the choice that keeps the records without a value, as the server names it. */
export const EMPTY_OPTION = '__empty';

/** The most options a select filter lists without a search field above them. */
export const SEARCH_THRESHOLD = 7;

/** The most options a filter's list renders at once; a longer one renders the rows in view. */
export const VIRTUALIZE_THRESHOLD = 100;

/** Whether the layout keeps the filters behind a Filters button, in a dropdown or a modal. */
export function opensFilters(layout: FiltersLayout): boolean {
    return layout === 'dropdown' || layout === 'modal';
}

/**
 * The size of the list's container from which a layout puts the filters beside the records, below which they go
 * behind the Filters trigger, so that the records start above the fold in a narrow region: a sidebar from `4xl`
 * (56rem), and the filters above or below the records from `3xl` (48rem). A dropdown or a modal is behind the trigger
 * at every size, and has none.
 */
export function besideFrom(layout: FiltersLayout): '3xl' | '4xl' | null {
    if (opensFilters(layout)) return null;
    return sidebarSide(layout) ? '4xl' : '3xl';
}

/** The side of the list where a sidebar layout puts the filters, or `null` for a layout that isn't a sidebar. */
export function sidebarSide(layout: FiltersLayout): 'start' | 'end' | null {
    if (layout.startsWith('before')) return 'start';
    return layout.startsWith('after') ? 'end' : null;
}

/** Whether the user can collapse the filters that the layout puts beside or above the list. */
export function isCollapsible(layout: FiltersLayout): boolean {
    return COLLAPSIBLE_LAYOUTS.includes(layout);
}

const COLLAPSIBLE_LAYOUTS: FiltersLayout[] = [
    'aboveContentCollapsible',
    'beforeContentCollapsible',
    'afterContentCollapsible',
];

/**
 * Whether a change of a filter waits for Apply, which runs one list query for every change: the table's `deferFilters`,
 * or by default, behind a Filters button, as Filament does, while the filters beside the list apply as they change.
 */
export function defersFilters(table: Pick<Table, 'deferFilters'>, layout: FiltersLayout): boolean {
    return table.deferFilters ?? opensFilters(layout);
}

/** Whether the filter always shows, which `always_on` says. */
export function isAlwaysOn(filter: Filter): boolean {
    return filter.alwaysOn === true;
}

/**
 * The filters that show: every filter, or once one is always on, those that are, those that filter the list and those
 * the user added from the "Add filter" menu, in the table's order. The menu offers the others.
 */
export function shownFilters(filters: Filter[], values: Record<string, FilterValue>, added: string[]): Filter[] {
    if (!filters.some(isAlwaysOn)) return filters;
    return filters.filter(
        (filter) => isAlwaysOn(filter) || values[filter.name] !== undefined || added.includes(filter.name),
    );
}

/** How many filters `draft` sets otherwise than `applied` does, which a deferred form's Apply counts. */
export function changedFilters(applied: Record<string, FilterValue>, draft: Record<string, FilterValue>): number {
    const names = new Set([...Object.keys(applied), ...Object.keys(draft)]);
    return [...names].filter((name) => !sameJson(applied[name], draft[name])).length;
}

/** A part of a table's filters form with the filters it lays out, or `null` for the filters that no part names. */
export type FiltersFormPart = { part: FiltersFormComponent | null; filters: Filter[] };

/**
 * `filters` as the table's `filtersFormSchema` lays them out: each grid or section with the filters it names, in its
 * order, then those that no part names, in the table's order. A part without a filter to show is left out.
 */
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

/**
 * The query string's pairs for a filter's value: `filter[name]=value`, a list as `filter[name][]`, and a form's or a
 * query builder's fields by nested keys, as `filter[builder][0][constraint]`, which the server reads back.
 */
export function filterParams(key: string, value: FilterValue): [string, string][] {
    if (typeof value === 'string') return [[key, value]];
    if (Array.isArray(value)) return value.map((item) => [`${key}[]`, item]);
    return Object.entries(value).flatMap(([field, item]) => filterParams(`${key}[${field}]`, item));
}

/**
 * The label of a filter's choice that doesn't filter: a trashed filter's "Without deleted records", or a ternary or
 * select filter's `placeholder`, or "All".
 */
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

/**
 * A custom filter's value from its form's values: each field that holds a value, as the query string carries it, with
 * numbers and booleans as their text. `undefined` when no field holds one, so that the filter doesn't filter.
 */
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

/** The values that a custom filter's form starts with: the fields of its value, or none. */
export function formFilterRecord(value: FilterValue | undefined): Record<string, FilterValue> {
    return isObject(value) ? value : {};
}

/** A filter's value as a list: none, its one value, or its values. A form's fields aren't a list. */
export function toList(value: FilterValue | undefined): string[] {
    if (value === undefined) return [];
    if (typeof value === 'string') return [value];
    return Array.isArray(value) ? value : [];
}

/**
 * Whether a relationship filter searches the related records on the server: one whose options the page doesn't carry,
 * or a `searchable` one, whose preloaded options are only its first choices.
 */
export function searchesServer(filter: SelectFilter): boolean {
    return filter.relationship !== undefined && (filter.options === undefined || filter.searchable === true);
}

/**
 * A select filter's options that the page carries, which the server sends as labels keyed by value, after the choice
 * that keeps the records without a value when the filter has one.
 */
export function selectOptions(filter: SelectFilter, t: Translator): FilterOption[] {
    const empty =
        filter.emptyOption === true
            ? [{ value: EMPTY_OPTION, label: filter.emptyOptionLabel ?? t('table.filters.none') }]
            : [];
    const options = Object.entries(filter.options ?? {}).map(([value, label]) => ({ value, label }));
    return [...empty, ...options];
}

/** A ternary or trashed filter's choices but the one that doesn't filter. */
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

/**
 * Whether a select filter searches its options in a field above them: a `searchable` one, a relationship filter that
 * searches the server, and one with more than `SEARCH_THRESHOLD` options.
 */
export function searchesOptions(filter: SelectFilter, options: FilterOption[]): boolean {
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

/** What a filter's chip says it keeps, such as "Status: Draft, Published" or "Created from 2026-01-01". */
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
