import type { ResourceRecord, TableQuery } from '@halogenhq/core';
import { exceptAfter, rangeKeys } from '@halogenhq/core/table';
import type { RowSelectionState, Table } from '@tanstack/react-table';
import { useEffect, useEffectEvent, useRef, useState } from 'react';
import type { ListFeatures } from '@/lib/table-features';

// The parts of a list's table that hold its selection.
export type SelectionTable = Pick<
    Table<ListFeatures, ResourceRecord>,
    'atoms' | 'getRowModel' | 'getIsAllPageRowsSelected' | 'getIsSomePageRowsSelected' | 'setRowSelection'
>;

export type BulkSelection = ReturnType<typeof useBulkSelection>;

// A selection that a select's modal holds: the table shows it, and passes on what the user changes.
type HeldSelection = { selected: RowSelectionState; onSelect: (changed: Selected) => void };

const NONE: string[] = [];

// The table holds the selected keys, which each part that shows them subscribes to (TanStack's `Subscribe`), so that a
// checkbox leaves the list as it is. Every change goes through here, since the selection is kept across pages, a new
// search, column search, filter or tab clears it, and `except` keeps the rows deselected since every matching record was
// selected.
export function useBulkSelection(table: SelectionTable, query: TableQuery, held?: HeldSelection) {
    const [allMatching, setAllMatching] = useState(false);
    const [except, setExcept] = useState(NONE);
    // The row clicked last, which a shift-click selects from.
    const anchor = useRef<string | null>(null);
    const scope = JSON.stringify([query.search, query.searchColumns, query.filters, query.tab]);
    // The rows of the page that may be selected, in the order they show.
    const keys = table
        .getRowModel()
        .rows.filter((row) => row.getCanSelect())
        .map((row) => row.id);

    // With every matching record selected, each page's rows show selected, but those left out.
    const page = keys.join('\n');
    const showPage = useEffectEvent(() =>
        table.setRowSelection((current) =>
            selectedOnly({ ...current, ...states(keys, (key) => !except.includes(key)) }),
        ),
    );
    useEffect(() => {
        if (allMatching) showPage();
    }, [allMatching, page]);

    const clear = () => {
        table.setRowSelection({});
        setAllMatching(false);
        setExcept(NONE);
        anchor.current = null;
    };
    // After the page's rows show selected, since a visit brings its records with its query.
    const startOver = useEffectEvent(clear);
    const selectedIn = useRef(scope);
    useEffect(() => {
        if (selectedIn.current === scope) return;
        selectedIn.current = scope;
        startOver();
    }, [scope]);

    const showHeld = useEffectEvent(() => {
        if (held) table.setRowSelection(held.selected);
    });
    useEffect(() => showHeld(), [held?.selected]);

    const select = (changed: Selected) => {
        if (held) return held.onSelect(changed);
        const next = { ...table.atoms.rowSelection.get(), ...changed };
        if (allMatching) setExcept((current) => exceptAfter(current, keys, next));
        table.setRowSelection(selectedOnly(next));
    };

    // `range` covers every row from the one clicked last to `key`, in `order`.
    const toggle = (key: string, selected: boolean, range: boolean, order = keys) => {
        const rows = range ? rangeKeys(order, anchor.current, key) : [key];
        anchor.current = key;
        select(states(rows, () => selected));
    };

    const toggleRow = (key: string) => {
        if (keys.includes(key)) select({ [key]: !isSelected(table.atoms.rowSelection.get(), key) });
    };

    const togglePage = (selected: boolean) => select(states(keys, () => selected));

    const selectAll = () => {
        setExcept(NONE);
        setAllMatching(true);
    };

    return { toggle, toggleRow, togglePage, allMatching, selectAll, except, clear };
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

export const isSelected = (selection: RowSelectionState, key: string) => Object.hasOwn(selection, key);

export const isNoneSelected = (selection: RowSelectionState) => Object.keys(selection).length === 0;
