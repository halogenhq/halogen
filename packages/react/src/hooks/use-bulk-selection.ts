import type { TableQuery } from '@halogenhq/core';
import { functionalUpdate, type RowSelectionState, type Updater } from '@tanstack/react-table';
import { useEffect, useState } from 'react';

export type BulkSelection = ReturnType<typeof useBulkSelection>;

/**
 * The selected rows, kept across pages, and whether every record the search and filters match is selected.
 * A new search or filter clears both, and deselecting any row leaves "all matching".
 */
export function useBulkSelection(query: TableQuery) {
    const [rowSelection, setRowSelection] = useState<RowSelectionState>({});
    const [allMatching, setAllMatching] = useState(false);
    const scope = JSON.stringify([query.search, query.filters]);

    const clear = () => {
        setRowSelection({});
        setAllMatching(false);
    };

    useEffect(clear, [scope]);

    const onRowSelectionChange = (updater: Updater<RowSelectionState>) => {
        const next = functionalUpdate(updater, rowSelection);
        if (Object.keys(rowSelection).some((id) => !next[id])) setAllMatching(false);
        setRowSelection(next);
    };

    return { rowSelection, onRowSelectionChange, allMatching, setAllMatching, clear };
}
