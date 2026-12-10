import {
    readStorage,
    removeStorage,
    userStorageKey,
    writeStorage,
    type FilterValue,
    type Records,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import {
    cappedTotal,
    LIST_SEARCH,
    listParams,
    namespaced,
    paginationSummary,
    querySearches as searchesOf,
    RECORD_PROPS,
    sameSearches,
    searchDebounce,
    searchParams,
    sortLevels,
    withoutCarriedTotal,
    withoutNamespace,
    type ListParams,
} from '@halogenhq/core/table';
import { router, usePage } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { useEffect, useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { useTranslator } from '@/lib/i18n';
import type { ClientTable } from '@/lib/table-features';

/**
 * How long, in milliseconds, the records of the table's last visit stay before their summary is announced, so that
 * quick changes, such as paging through, are read once.
 */
const ANNOUNCE_DELAY = 500;

type Options = {
    resource: Resource;
    /** The list's address: the resource's index. */
    base: string;
    query: TableQuery;
    records: Records;
    searchCapped: boolean;
    /** The query's filters, without its tab. */
    filters: Record<string, FilterValue>;
    tab: string | undefined;
    /** An embedded table's namespace in its page's query string, and the page's prop that holds it. */
    embedded?: { namespace: string; prop: string };
    /** Other props of the page that read the list's query, which each change of it reloads. */
    queryProps: string[];
    client: ClientTable | undefined;
    infinite: boolean;
};

/**
 * What a list's query does: its visits after a search, a filter, a tab, a page, a sort or a group, the searches as the
 * inputs hold them until they search, the summary that a visit announces, and the query that the browser remembers.
 * A client-side table sorts and searches in the browser, and shows its query in the address without a request.
 */
export function useListQuery({
    resource,
    base,
    query,
    records,
    searchCapped,
    filters,
    tab,
    embedded,
    queryProps,
    client,
    infinite,
}: Options) {
    const { panel, auth } = usePage().props;
    const t = useTranslator();
    const querySearches = useMemo(() => searchesOf(query), [query.search, query.searchColumns]);
    const [searches, setSearches] = useState<Record<string, string>>(querySearches);
    // The searches the list was last visited with, which the inputs follow when a visit changes them.
    const searched = useRef(querySearches);
    const [loading, setLoading] = useState(false);

    // The schema and `canCreate` don't change with the query; the abilities, URLs and actions belong to the records.
    // An embedded table is one prop of its page, which holds all of them.
    const visitOptions = {
        preserveState: true,
        preserveScroll: true,
        replace: true,
        only: embedded ? [embedded.prop] : [...RECORD_PROPS, 'query', ...queryProps],
        // A visit of its own starts the pages of a list that scrolls infinitely again, rather than joining them.
        reset: infinite ? RECORD_PROPS : undefined,
        onStart: () => setLoading(true),
        onFinish: () => setLoading(false),
    };

    const params = (changes: ListParams, next = filters, defaults = false) =>
        listParams(resource.table, query, tab, next, changes, defaults);

    // A visit of the table's own, after a search, a filter, a tab, a page or a sort, announces the summary of the
    // records it brings, which a screen reader otherwise doesn't hear of (WCAG 2.2 SC 4.1.3).
    const announcing = useRef(false);
    useEffect(() => {
        if (!announcing.current) return;
        const timer = setTimeout(() => {
            announcing.current = false;
            announce(paginationSummary(records, t, cappedTotal(records, resource.table.countLimit, searchCapped)));
        }, ANNOUNCE_DELAY);
        return () => clearTimeout(timer);
    }, [records]);

    /** Visits the list with `changes` to its query string, filtered by `next`, as `listParams` builds it. */
    const visit = (changes: ListParams, next = filters, defaults = false) => {
        announcing.current = true;
        const state = params(changes, next, defaults);
        if (embedded)
            router.get(
                withoutNamespace(window.location.href, embedded.namespace),
                namespaced(embedded.namespace, state),
                visitOptions,
            );
        else router.get(base, state, visitOptions);
    };

    /**
     * Shows a sort or a search of a client-side table, which the browser applies itself, in the list's address and its
     * `query` prop, without a request.
     */
    const showQuery = (changes: ListParams, next: Partial<TableQuery>) => client?.show(base, params(changes), next);

    const sortBy = (sort: string | undefined) =>
        client ? showQuery({ sort }, { sort: sortLevels(sort) }) : visit({ sort, page: undefined });

    const applyFilters = (next: Record<string, FilterValue>) => visit({ page: undefined }, next);
    const changeFilter = (name: string, value: FilterValue | undefined) => {
        const next = { ...filters };
        if (value === undefined) delete next[name];
        else next[name] = value;
        applyFilters(next);
    };

    const reset = () => {
        const cleared = Object.fromEntries(Object.keys(searches).map((name) => [name, '']));
        searched.current = cleared;
        setSearches(cleared);
        visit({ ...searchParams(cleared), page: undefined }, {}, true);
    };

    /** Searches what the inputs hold, unless the list was last visited with it. */
    const commitSearch = (next = searches) => {
        if (sameSearches(next, searched.current)) return;
        searched.current = next;
        if (!client) return visit({ ...searchParams(next), page: undefined });
        const { [LIST_SEARCH]: search, ...columns } = next;
        showQuery(searchParams(next), {
            search: search || null,
            searchColumns: Object.fromEntries(Object.entries(columns).filter(([, value]) => value)),
        });
    };

    useEffect(() => {
        if (sameSearches(querySearches, searched.current)) return;
        searched.current = querySearches;
        setSearches(querySearches);
    }, [querySearches]);

    // The inputs search as the user types, once they have been still for the table's debounce, unless the table
    // searches as an input loses the focus.
    const debounce = searchDebounce(resource.table);
    useEffect(() => {
        if (resource.table.searchOnBlur || sameSearches(searches, searched.current)) return;
        const timer = setTimeout(() => commitSearch(searches), debounce);
        return () => clearTimeout(timer);
    }, [searches]);
    /** The props of the search input of the column `name`, or of the list's own under `LIST_SEARCH`. */
    const searchInput = (name: string) => ({
        value: searches[name] ?? '',
        onValueChange: (value: string) => setSearches((current) => ({ ...current, [name]: value })),
        onBlur: resource.table.searchOnBlur ? () => commitSearch() : undefined,
        onKeyDown: resource.table.searchOnBlur
            ? (event: KeyboardEvent<HTMLInputElement>) => event.key === 'Enter' && commitSearch()
            : undefined,
    });

    // The browser remembers the user's last query of the list, which a visit from another page to the list without
    // one, such as from the sidebar or after a save or a delete, returns to (D22). A list that the browser loads by its
    // address shows what the address says. An embedded table's state is its page's, which the page's address holds,
    // and a table without query persistence forgets its query, as one that searches readers' emails must.
    const listKey = userStorageKey('list', { auth, panel }, base);
    const restored = useRef(false);
    useEffect(() => {
        if (embedded) return;
        if (resource.table.withoutQueryPersistence) return removeStorage(listKey);
        const current = window.location.search.slice(1);
        if (!restored.current) {
            restored.current = true;
            const loaded = isDocumentLoad();
            const stored = readStorage(listKey);
            if (current === '' && stored && !loaded) {
                router.visit(`${base}?${stored}`, visitOptions);
                return;
            }
        }
        writeStorage(listKey, withoutCarriedTotal(current));
    }, [query]);

    return { loading, visit, visitOptions, sortBy, applyFilters, changeFilter, reset, searchInput };
}

/** Whether no list has rendered since the browser loaded the document. */
let firstList = true;

/**
 * Whether the list renders as the page that the browser loaded, rather than after a visit from another page. Only
 * the first list that renders after the load can be.
 */
function isDocumentLoad() {
    const [load] = performance.getEntriesByType('navigation');
    const loaded = firstList && load?.name === window.location.href;
    firstList = false;
    return loaded;
}
