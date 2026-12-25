import { watchScrollEdges } from '@halogenhq/core';
import { watchPinnedOffsets, watchStickyHeader, watchTableFit } from '@halogenhq/core/table';
import { useEffect, useLayoutEffect, type RefObject } from 'react';

// How a list's table scrolls: sideways in its box, under its pinned columns and their shadows, and down the page under
// its header, which stays in view.

type TableRef = RefObject<HTMLTableElement | null>;

// The registry's table scrolls in the container that it wraps itself in.
const boxOf = (table: TableRef) => table.current?.parentElement ?? null;

// `key` names the pinned columns, whose change measures them anew.
export function usePinnedOffsets(table: TableRef, key: string) {
    useLayoutEffect(() => {
        const box = boxOf(table);
        return box ? watchPinnedOffsets(box) : undefined;
    }, [table, key]);
}

// `key` names what the width comes from, whose change measures it anew, as the first action to show (`hasActions`) does.
export function useTableFit(table: TableRef, key: string, hasActions: boolean) {
    useLayoutEffect(() => {
        const box = boxOf(table);
        return box && table.current ? watchTableFit(box, table.current) : undefined;
    }, [table, key, hasActions]);
}

export function useStickyHeader(
    table: TableRef,
    head: RefObject<HTMLTableSectionElement | null>,
    cover: RefObject<HTMLElement | null>,
) {
    useEffect(() => {
        const box = boxOf(table);
        return box && head.current ? watchStickyHeader(box, head.current, () => cover.current) : undefined;
    }, [table, head, cover]);
}

export function useScrollEdges(frame: RefObject<HTMLElement | null>, table: TableRef) {
    useEffect(() => watchScrollEdges(frame.current, boxOf(table)), [frame, table]);
}
