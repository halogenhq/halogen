import { router } from '@inertiajs/core';
import type { ColumnSummaries, TableQuery } from './contract.gen';
import { isWriting, subscribeToVisits } from './writes';

const PROP = 'allSummaries';

// The page's summaries of every record that the list matches, or `undefined` while they are on their way, and `null`
// for a table without any.
type Summaries = ColumnSummaries | null | undefined;

export type AllSummariesOptions = { values: Summaries; query: TableQuery; clientSide: boolean };

type AllSummaries = {
    subscribe: (listener: () => void) => () => void;
    // The query that the summaries are of, which changes as the next ones come.
    getSnapshot: () => string;
    // A renderer sets them after each of its renders.
    setOptions: (options: AllSummariesOptions) => void;
    // Once the list shows, until the function that it returns runs.
    start: () => () => void;
    // What the footer shows, for the page as it renders.
    shown: (options: AllSummariesOptions) => Summaries;
};

// The summaries of every record that a list matches. The page asks for them once it shows, and a change of the search,
// the filters or the tab asks for its own, after the rows that it brings and the write in flight. The history gives
// the page back with the summaries that it held, of whichever query.
export function createAllSummaries(initial: AllSummariesOptions): AllSummaries {
    const listeners = new Set<() => void>();
    let options = initial;
    let summarized = router.restore<string>(PROP) ?? matching(initial);
    // A write's visit brings the page without them, which shows the last ones until the next come.
    let last = initial.values;
    let followed: string | undefined;
    let cancel = () => {};
    let remembered: string | undefined;

    const isStale = ({ values, ...query }: AllSummariesOptions) => values !== null && summarized !== matching(query);

    const follow = () => {
        const wanted = matching(options);
        const stale = isStale(options);
        if (stale && remembered !== summarized) {
            remembered = summarized;
            router.remember(summarized, PROP);
        }
        // Those of the earlier query, when they are still on their way, would replace the ones asked for before they
        // came.
        const asks = stale && options.values !== undefined && !isWriting();
        const state = JSON.stringify([asks, stale, options.values !== undefined, wanted]);
        if (state === followed) return;
        followed = state;
        cancel();
        cancel = () => {};
        if (!asks) return;
        router.reload({
            only: [PROP],
            preserveErrors: true,
            onCancelToken: (token) => {
                cancel = () => token.cancel();
            },
            onSuccess: () => {
                summarized = wanted;
                remembered = wanted;
                router.remember(wanted, PROP);
                listeners.forEach((listener) => listener());
            },
        });
    };

    let started = false;
    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => summarized,
        setOptions: (next) => {
            options = next;
            if (next.values !== undefined) last = next.values;
            if (started) follow();
        },
        start: () => {
            started = true;
            const stop = subscribeToVisits(follow);
            follow();
            return () => {
                started = false;
                followed = undefined;
                stop();
                cancel();
            };
        },
        shown: (shown) => {
            if (isStale(shown)) return undefined;
            return shown.values === undefined ? last : shown.values;
        },
    };
}

// A client-side table searches in the browser, which the summaries don't follow.
function matching({ query: { search, searchColumns, filters, tab }, clientSide }: Omit<AllSummariesOptions, 'values'>) {
    return JSON.stringify(clientSide ? [filters, tab] : [filters, tab, search, searchColumns]);
}
