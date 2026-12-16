import type { ColumnSummaries, TableQuery } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import { useIsWriting } from '@/lib/writes';

const PROP = 'allSummaries';

// The summaries of every record that the list matches, or `undefined` while they are on their way. The page asks for
// them once it shows, and a change of the search, the filters or the tab asks for its own after the rows it brings.
export function useAllSummaries(
    values: ColumnSummaries | null | undefined,
    { search, searchColumns, filters, tab }: TableQuery,
    clientSide: boolean,
): ColumnSummaries | null | undefined {
    // A client-side table searches in the browser, which the summaries don't follow.
    const matching = JSON.stringify(clientSide ? [filters, tab] : [filters, tab, search, searchColumns]);
    const [summarized, setSummarized] = useState(() => router.restore<string>(PROP) ?? matching);
    // A write's visit brings the page without them, which shows the last ones until the next come.
    const [last, setLast] = useState(values);
    if (values !== undefined && values !== last) setLast(values);
    const isStale = values !== null && summarized !== matching;
    // Those of the earlier query, when they are still on their way, would replace the ones asked for before they came.
    const hasCome = values !== undefined;
    const writing = useIsWriting();

    // The history gives the page back with the summaries that it held, of whichever query.
    useEffect(() => {
        if (isStale) router.remember(summarized, PROP);
    }, [isStale, summarized]);

    useEffect(() => {
        if (!isStale || !hasCome || writing) return;
        let request: { cancel: () => void } | undefined;
        router.reload({
            only: [PROP],
            preserveErrors: true,
            onCancelToken: (token) => {
                request = token;
            },
            onSuccess: () => {
                setSummarized(matching);
                router.remember(matching, PROP);
            },
        });
        return () => request?.cancel();
    }, [isStale, hasCome, writing, matching]);

    if (isStale) return undefined;
    return values === undefined ? last : values;
}
