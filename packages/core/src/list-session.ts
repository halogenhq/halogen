import { mergeDataIntoQueryString, router, type RequestPayload } from '@inertiajs/core';
import { announce } from '@ui-sdk/core';
import type {
    FilterValue,
    ListLayout,
    Records,
    Resource,
    SortLevel,
    Table,
    TableQuery,
    TableWidgetData,
} from './contract.gen';
import { isBuiltinFilter } from './filters';
import type { Translator } from './i18n';
import { RECORD_PROPS } from './record-props';
import { arrivalQuery, rememberedQuery, rememberQuery } from './remembered-query';
import { groupParam } from './table-group';
import { cappedTotal, paginationSummary, withoutCarriedTotal } from './table-pagination';
import {
    GROUP,
    LIST_SEARCH,
    listParams,
    namespaced,
    querySearches,
    sameSearches,
    searchParams,
    withoutLimits,
    withoutNamespace,
    withoutPlace,
    type ListParams,
} from './table-query';
import { sortLevels } from './table-sort';
import type { StorageOwner } from './user-storage';

// How long, in milliseconds, the records of the list's last visit stay before their summary is announced, so that quick
// changes, such as paging through, are read once.
export const ANNOUNCE_DELAY = 500;

type Pending = { tab?: string; sort?: SortLevel[]; filters?: Record<string, FilterValue> };

const NOTHING_PENDING: Pending = {};

// A visit's query, as its difference from the one that the list shows. `defaults` leaves the filters to the server.
type Asked = { changes: ListParams; filters: Record<string, FilterValue>; defaults: boolean; pending: Pending };

type ListSnapshot = {
    // While a visit loads the next records.
    loading: boolean;
    // The tab, the sort and the filters that this visit asks for, which the list marks before the records come.
    pending: Pending;
    // What the search inputs start from, which changes only as something other than them moves the searches, as a reset
    // or the browser's history does.
    searched: Record<string, string>;
};

// What the page shows of the list.
export type ListSessionOptions = {
    resource: Resource;
    // The list's address, as `listUrl` gives it.
    base: string;
    query: TableQuery;
    records: Records;
    searchCapped: boolean;
    // Whether the server opens the bare list with the user's default view.
    hasDefaultView: boolean;
    // Other props of the page that read the list's query, which each change of it reloads.
    queryProps: string[];
    // The page's shared props, whose user and tenant the browser remembers the query for.
    owner: StorageOwner;
    t: Translator;
    // A table that another page embeds: its namespace in the page's query string, and the page's prop that holds it.
    embedded?: { namespace: string; prop: string };
    // In place of the page's visit, when what opened the table loads it, as a select's modal does.
    load?: (params: ListParams) => void;
    // Whether it does.
    loading?: boolean;
};

export type ListSession = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => ListSnapshot;
    // A renderer sets them after each of its renders.
    setOptions: (options: ListSessionOptions) => void;
    // Once the list shows, until the function that it returns runs.
    start: () => () => void;
    // Such as `{ page: 2 }`.
    visit: (changes: ListParams) => void;
    // A saved view's URL.
    open: (url: string) => void;
    // Such as `-published_at,title`, or none for the default order.
    sort: (sort: string | undefined) => void;
    group: (group: SortLevel | null) => void;
    // None for the rows.
    showLayout: (layout: ListLayout | undefined) => void;
    showTab: (tab: string) => void;
    // The content locale that the translatable columns show, which the server reads their values in.
    showLocale: (locale: string) => void;
    // Every filter that is on.
    filter: (filters: Record<string, FilterValue>) => void;
    // One filter, which `undefined` turns off.
    changeFilter: (name: string, value: FilterValue | undefined) => void;
    // What the search inputs hold, unless the list last searched with it.
    search: (searches: Record<string, string>) => void;
    // Back to no search and the filters' defaults.
    reset: () => void;
};

// The props that one layout alone draws.
const LAYOUT_PROPS: Record<string, ListLayout> = { boardColumns: 'board', plannerRows: 'planner' };

// What a list's query does, which a renderer creates once for the life of the list: its visits, the summary that a
// visit announces, and the query that the browser remembers. A client-side table sorts and searches in the browser, and
// shows its query in the address without a request.
export function createListSession(initial: ListSessionOptions): ListSession {
    const listeners = new Set<() => void>();
    let options = initial;
    // What the list last searched with.
    let committed = querySearches(initial.query);
    let snapshot: ListSnapshot = { loading: false, pending: NOTHING_PENDING, searched: committed };
    // The visit in flight, which the next change adds to.
    let asked: Asked | null = null;
    let started = false;
    let arrived = false;
    let announcing = false;
    let announcement: ReturnType<typeof setTimeout> | undefined;

    const show = (changes: Partial<ListSnapshot>) => {
        snapshot = { ...snapshot, ...changes };
        listeners.forEach((listener) => listener());
    };

    // The schema and `canCreate` don't change with the query; the abilities, URLs and actions belong to the records.
    // An embedded table is one prop of its page, which holds all of them.
    const visitOptions = (layout: unknown, visit: Asked | null) => {
        const { resource, queryProps, embedded } = options;
        const props = RECORD_PROPS.filter((prop) => !(prop in LAYOUT_PROPS) || LAYOUT_PROPS[prop] === layout);
        return {
            preserveState: true,
            preserveScroll: true,
            replace: true,
            only: embedded ? [embedded.prop] : [...props, 'query', ...queryProps],
            // A visit of its own starts the pages of a list that scrolls infinitely again, rather than joining them.
            reset: resource.table.infiniteScroll && !embedded ? RECORD_PROPS : undefined,
            onStart: () => {
                asked = visit;
                show({ loading: true, pending: visit?.pending ?? NOTHING_PENDING });
            },
            onFinish: () => {
                asked = null;
                show({ loading: false, pending: NOTHING_PENDING });
            },
        };
    };

    const params = (changes: ListParams, filters = options.query.filters, defaults = false) => {
        const { table } = options.resource;
        const next = listParams(table, options.query, shownTab(table, options.query), filters, changes, defaults);
        // An embedded table shows its page's content locale, which the page's own `?locale=` names.
        if (options.embedded) delete next.locale;
        return next;
    };

    const visit = (
        changes: ListParams,
        {
            filters,
            defaults = false,
            pending,
        }: { filters?: Record<string, FilterValue>; defaults?: boolean; pending?: Pending } = {},
    ) => {
        const { base, embedded, load } = options;
        const { filters: landed } = options.query;
        const before = asked ?? { changes: {}, filters: landed, defaults: false, pending: NOTHING_PENDING };
        const visit: Asked = {
            changes: { ...before.changes, ...changes },
            filters: filters ?? before.filters,
            defaults: filters ? defaults : before.defaults,
            pending: { ...before.pending, ...pending, ...(filters && { filters }) },
        };
        const next = params(visit.changes, visit.defaults ? {} : visit.filters, visit.defaults);
        announcing = true;
        if (load) {
            asked = visit;
            if (options.loading) show({ pending: visit.pending });
            load(next);
        } else if (embedded)
            router.get(
                withoutNamespace(window.location.href, embedded.namespace),
                namespaced(embedded.namespace, next),
                visitOptions(next.layout, visit),
            );
        else router.get(base, next, visitOptions(next.layout, visit));
    };

    const open = (url: string) =>
        router.visit(url, visitOptions(new URLSearchParams(url.split('?')[1]).get('layout'), null));

    // The answer to a visit in flight would drop a change that the address alone holds, so that one goes with it.
    const inBrowser = () => options.resource.table.clientSide === true && !options.embedded && !asked;

    const showQuery = (changes: ListParams, next: Partial<TableQuery>) => {
        const [url] = mergeDataIntoQueryString('get', options.base, params(changes) as RequestPayload);
        router.replace({
            url,
            preserveState: true,
            preserveScroll: true,
            props: (current) => ({ ...current, query: { ...(current.query as TableQuery), ...next } }),
        });
    };

    const filter = (filters: Record<string, FilterValue>) => visit({ page: undefined }, { filters });

    // A visit of the list's own announces the summary of the records it brings, which a screen reader otherwise doesn't
    // hear of (WCAG 2.2 SC 4.1.3).
    const announceSummary = () => {
        const { records, resource, searchCapped, t } = options;
        announcing = false;
        announce(
            paginationSummary(records, resource, t, cappedTotal(records, resource.table.countLimit, searchCapped)),
        );
    };

    // The browser remembers the user's last query of the list, which the panel's links to the list carry, so only a
    // redirect, such as a save's or a delete's, arrives at the list without it (D22). An embedded table's state is its
    // page's, which the page's address holds. A table without query persistence remembers none, as one that searches
    // readers' emails must, and neither does one with a default view, which the server opens the bare list with.
    const remember = () => {
        const { resource, base, owner, hasDefaultView, embedded, load } = options;
        if (embedded || load) return;
        if (resource.table.withoutQueryPersistence) return rememberQuery('list', owner, base, '');
        const current = withoutCarriedTotal(window.location.search.slice(1));
        const next = arrived
            ? undefined
            : arrivalQuery(current, rememberedQuery('list', owner, base), { loaded: isDocumentLoad(), hasDefaultView });
        arrived = true;
        rememberQuery('list', owner, base, hasDefaultView ? '' : (next ?? current));
        if (next) open(`${base}?${next}`);
        // The server leaves a partial reload of the bare list as it is.
        else if (next === '') router.visit(base, { replace: true });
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
            if (asked && next.load) {
                if (next.loading) {
                    if (!previous.loading) show({ pending: asked.pending });
                } else if (previous.loading || next.query !== previous.query) {
                    // It answered, or failed to.
                    asked = null;
                    show({ pending: NOTHING_PENDING });
                }
            }
            if (next.query !== previous.query) {
                const searches = querySearches(next.query);
                if (!sameSearches(searches, committed)) {
                    committed = searches;
                    show({ searched: searches });
                }
            }
            if (announcing && next.records !== previous.records) {
                clearTimeout(announcement);
                announcement = setTimeout(announceSummary, ANNOUNCE_DELAY);
            }
            if (started && (next.query !== previous.query || next.hasDefaultView !== previous.hasDefaultView))
                remember();
        },
        start: () => {
            started = true;
            remember();
            return () => {
                started = false;
                clearTimeout(announcement);
            };
        },
        visit: (changes) => visit(changes),
        open,
        sort: (sort) => {
            const levels = sortLevels(sort);
            if (inBrowser()) showQuery({ sort }, { sort: levels });
            else visit({ sort, page: undefined }, { pending: { sort: levels } });
        },
        group: (group) => visit({ [GROUP]: groupParam(options.resource.table, group), page: undefined }),
        showLayout: (layout) => visit({ layout, page: undefined, ...withoutPlace(options.query) }),
        showTab: (tab) => visit({ tab, page: undefined }, { pending: { tab } }),
        showLocale: (locale) => visit({ locale, page: undefined }),
        filter,
        changeFilter: (name, value) => {
            const filters = asked?.filters ?? options.query.filters;
            const { [name]: _, ...others } = filters;
            filter(value === undefined ? others : { ...filters, [name]: value });
        },
        search: (searches) => {
            if (sameSearches(searches, committed)) return;
            committed = searches;
            const changes = searchParams(searches);
            if (!inBrowser()) return visit({ ...changes, page: undefined });
            const { [LIST_SEARCH]: search, ...columns } = searches;
            showQuery(changes, {
                search: search || null,
                searchColumns: Object.fromEntries(Object.entries(columns).filter(([, value]) => value)),
            });
        },
        reset: () => {
            committed = Object.fromEntries(Object.keys(committed).map((name) => [name, '']));
            show({ searched: committed });
            visit(
                { ...searchParams(committed), page: undefined },
                { filters: defaultFilters(options.resource.table), defaults: true },
            );
        },
    };
}

function defaultFilters({ filters }: Table): Record<string, FilterValue> {
    return Object.fromEntries(
        filters.flatMap((filter) =>
            isBuiltinFilter(filter) && 'default' in filter && filter.default !== undefined
                ? [[filter.name, filter.default]]
                : [],
        ),
    );
}

// The query's tab, or the table's default, or its first.
export function shownTab(table: Table, query: TableQuery): string | undefined {
    return query.tab ?? table.defaultTab ?? table.tabs?.[0]?.name;
}

// Whether no list has started since the browser loaded the document.
let firstList = true;

// Only the first list that starts after the load can be the page that the browser loaded, rather than one after a visit
// from another page.
function isDocumentLoad() {
    const [load] = performance.getEntriesByType('navigation');
    const loaded = firstList && load?.name === window.location.href;
    firstList = false;
    return loaded;
}

// The list's query as the pages of its records carry it, empty for the list as it opens by itself, or none for a
// resource whose records lead to no other. It names no page, since the records go on past the one that the list shows.
export function carriedList(resource: Resource, query: TableQuery): string | undefined {
    if (resource.withoutRecordNavigation) return undefined;
    return withListQuery('/', resource, query, { lens: resource.lens }).slice('/?'.length);
}

// The resource's list with what the widget's table shows, from its first page, or none for a widget without a list.
export function widgetListUrl({ listUrl, resource, query }: TableWidgetData): string | undefined {
    return listUrl && withListQuery(listUrl, resource, query);
}

function withListQuery(url: string, { table }: Resource, query: TableQuery, changes: ListParams = {}) {
    const params = listParams(table, query, shownTab(table, query), query.filters, {
        page: undefined,
        per_page: undefined,
        ...withoutLimits(query),
        ...changes,
    });
    return mergeDataIntoQueryString('get', url, params as RequestPayload)[0];
}
