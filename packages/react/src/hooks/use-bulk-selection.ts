import type { TableQuery } from '@halogenhq/core';
import { exceptAfter, rangeKeys, type TableSelection } from '@halogenhq/core/table';
import { functionalUpdate, type RowSelectionState, type Updater } from '@tanstack/react-table';
import { useEffect, useEffectEvent, useRef, useState } from 'react';

export type BulkSelection = ReturnType<typeof useBulkSelection>;

// The selection is kept across pages, and a new search, column search, filter or tab clears it. `except` keeps the rows
// deselected since every matching record was selected. `keys` are the rows of the page that may be selected, in the
// order they show.
export function useBulkSelection(query: TableQuery, keys: string[]) {
    const [rowSelection, setRowSelection] = useState<RowSelectionState>({});
    const [allMatching, setAllMatching] = useState(false);
    const [except, setExcept] = useState<string[]>([]);
    // The row clicked last, which a shift-click selects from.
    const anchor = useRef<string | null>(null);
    const scope = JSON.stringify([query.search, query.searchColumns, query.filters, query.tab]);

    const clear = () => {
        setRowSelection({});
        setAllMatching(false);
        setExcept([]);
        anchor.current = null;
    };

    useEffect(clear, [scope]);

    // With every matching record selected, each page's rows show selected, but those left out.
    const page = keys.join('\n');
    const showPage = useEffectEvent(() =>
        setRowSelection((current) => selectedOnly({ ...current, ...states(keys, (key) => !except.includes(key)) })),
    );
    useEffect(() => {
        if (allMatching) showPage();
    }, [allMatching, page]);

    const select = (next: Selected) => {
        if (allMatching) setExcept((current) => exceptAfter(current, keys, next));
        setRowSelection(selectedOnly(next));
    };

    const onRowSelectionChange = (updater: Updater<RowSelectionState>) =>
        select(functionalUpdate(updater, rowSelection));

    // `range` covers every row from the one clicked last to `key`, in `order`.
    const toggle = (key: string, selected: boolean, range: boolean, order = keys) => {
        const rows = range ? rangeKeys(order, anchor.current, key) : [key];
        anchor.current = key;
        select({ ...rowSelection, ...states(rows, () => selected) });
    };

    const selectAll = () => {
        setExcept([]);
        setAllMatching(true);
    };

    const selection: TableSelection = allMatching
        ? { all: true, except }
        : { keys: Object.keys(rowSelection).filter((key) => rowSelection[key]) };

    return { rowSelection, onRowSelectionChange, toggle, allMatching, selectAll, except, selection, clear };
}

// By key, with the rows deselected as `false`.
type Selected = Record<string, boolean>;

function states(keys: string[], selected: (key: string) => boolean): Selected {
    return Object.fromEntries(keys.map((key) => [key, selected(key)]));
}

function selectedOnly(selection: Selected): RowSelectionState {
    return Object.fromEntries(
        Object.entries(selection)
            .filter(([, selected]) => selected)
            .map(([key]) => [key, true as const]),
    );
}
