import {
    readJson,
    removeStorage,
    userStorageKey,
    writeJson,
    type FilterValue,
    type Records,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import {
    cappedTotal,
    listParams,
    namespaced,
    paginationSummary,
    querySearches as searchesOf,
    RECORD_PROPS,
    sameSearches,
    searchParams,
    withoutCarriedTotal,
    withoutNamespace,
    type ListParams,
} from '@halogenhq/core/table';
import { router } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { useEffect, useEffectEvent, useMemo, useRef, useState } from 'react';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import type { ClientTable } from '@/lib/table-features';

// How long, in milliseconds, the records of the table's last visit stay before their summary is announced, so that quick
// changes, such as paging through, are read once.
const ANNOUNCE_DELAY = 500;

type Options = {
    resource: Resource;
    // The list's address: the resource's index.
    base: string;
    query: TableQuery;
    records: Records;
    searchCapped: boolean;
    filters: Record<string, FilterValue>;
    tab: string | undefined;
    // An embedded table's namespace in its page's query string, and the page's prop that holds it.
    embedded?: { namespace: string; prop: string };
    // Other props of the page that read the list's query, which each change of it reloads.
    queryProps: string[];
    client: ClientTable | undefined;
    infinite: boolean;
};

// What a list's query does: its visits after a search, a filter, a tab, a page, a sort or a group, the summary that a
// visit announces, and the query that the browser remembers. A client-side table sorts and searches in the browser, and
// shows its query in the address without a request.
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
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const { search, searchColumns } = query;
    const querySearches = useMemo(() => searchesOf({ search, searchColumns }), [search, searchColumns]);
    // The searches the list last searched with, and what the inputs start from, which changes only as something other
    // than the inputs moves the searches away from that, as a reset or the browser's history does.
    const committed = useRef(querySearches);
    const [searched, setSearched] = useState(querySearches);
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
    const announceSummary = useEffectEvent(() => {
        announcing.current = false;
        announce(paginationSummary(records, t, cappedTotal(records, resource.table.countLimit, searchCapped)));
    });
    useEffect(() => {
        if (!announcing.current) return;
        const timer = setTimeout(() => announceSummary(), ANNOUNCE_DELAY);
        return () => clearTimeout(timer);
    }, [records]);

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

    const sortBy = (sort: string | undefined) =>
        client ? client.sort(base, params({ sort }), sort) : visit({ sort, page: undefined });

    const applyFilters = (next: Record<string, FilterValue>) => visit({ page: undefined }, next);
    const changeFilter = (name: string, value: FilterValue | undefined) => {
        const next = { ...filters };
        if (value === undefined) delete next[name];
        else next[name] = value;
        applyFilters(next);
    };

    const reset = () => {
        const cleared = Object.fromEntries(Object.keys(committed.current).map((name) => [name, '']));
        committed.current = cleared;
        setSearched(cleared);
        visit({ ...searchParams(cleared), page: undefined }, {}, true);
    };

    // Searches what the inputs hold, unless the list was last visited with it.
    const commitSearch = (next: Record<string, string>) => {
        if (sameSearches(next, committed.current)) return;
        committed.current = next;
        const changes = searchParams(next);
        if (client) client.search(base, params(changes), next);
        else visit({ ...changes, page: undefined });
    };

    useEffect(() => {
        if (sameSearches(querySearches, committed.current)) return;
        committed.current = querySearches;
        setSearched(querySearches);
    }, [querySearches]);

    // The browser remembers the user's last query of the list, which a visit from another page to the list without
    // one, such as from the sidebar or after a save or a delete, returns to (D22). A list that the browser loads by its
    // address shows what the address says. An embedded table's state is its page's, which the page's address holds,
    // and a table without query persistence forgets its query, as one that searches readers' emails must.
    const listKey = userStorageKey('list', { auth, panel }, base);
    const restored = useRef(false);
    const remember = useEffectEvent(() => {
        if (embedded) return;
        if (resource.table.withoutQueryPersistence) return removeStorage(listKey);
        const current = window.location.search.slice(1);
        if (!restored.current) {
            restored.current = true;
            const loaded = isDocumentLoad();
            const stored = readJson(listKey, 'text');
            if (current === '' && stored && !loaded) {
                router.visit(`${base}?${stored}`, visitOptions);
                return;
            }
        }
        writeJson(listKey, withoutCarriedTotal(current), 'text');
    });
    useEffect(() => remember(), [query]);

    return { loading, visit, visitOptions, sortBy, applyFilters, changeFilter, reset, searched, commitSearch };
}

// Whether no list has rendered since the browser loaded the document.
let firstList = true;

// Only the first list that renders after the load can be the page that the browser loaded, rather than one after a
// visit from another page.
function isDocumentLoad() {
    const [load] = performance.getEntriesByType('navigation');
    const loaded = firstList && load?.name === window.location.href;
    firstList = false;
    return loaded;
}
