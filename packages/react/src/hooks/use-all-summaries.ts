import type { ColumnSummaries, TableQuery } from '@halogenhq/core';
import { createAllSummaries } from '@halogenhq/core/table';
import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from 'react';

// The summaries of every record that the list matches, or `undefined` while they are on their way, which core's
// `createAllSummaries` asks for.
export function useAllSummaries(
    values: ColumnSummaries | null | undefined,
    query: TableQuery,
    clientSide: boolean,
): ColumnSummaries | null | undefined {
    const options = { values, query, clientSide };
    const [session] = useState(() => createAllSummaries(options));
    useLayoutEffect(() => session.setOptions(options));
    useEffect(() => session.start(), [session]);
    useSyncExternalStore(session.subscribe, session.getSnapshot, session.getSnapshot);
    return session.shown(options);
}
