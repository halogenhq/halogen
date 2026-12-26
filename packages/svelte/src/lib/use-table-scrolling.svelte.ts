import { watchScrollEdges } from '@halogenhq/core';
import { watchPinnedOffsets, watchStickyHeader, watchTableFit } from '@halogenhq/core/table';

// How a list's table scrolls: sideways in its box, under its pinned columns and their shadows, and down the page under
// its header, which stays in view.

type TableRef = () => HTMLTableElement | null | undefined;

// The registry's table scrolls in the container that it wraps itself in.
const boxOf = (table: TableRef) => table()?.parentElement ?? null;

// `key` names the pinned columns, whose change measures them anew.
export function usePinnedOffsets(table: TableRef, key: () => string) {
    $effect(() => {
        key();
        const box = boxOf(table);
        if (box) return watchPinnedOffsets(box);
    });
}

// `key` names what the width comes from, whose change measures it anew, as the first action to show (`hasActions`) does.
export function useTableFit(table: TableRef, key: () => string, hasActions: () => boolean) {
    $effect(() => {
        key();
        hasActions();
        const element = table();
        const box = boxOf(table);
        if (element && box) return watchTableFit(box, element);
    });
}

export function useStickyHeader(
    table: TableRef,
    head: () => HTMLTableSectionElement | null | undefined,
    cover: () => HTMLElement | null | undefined,
) {
    $effect(() => {
        const box = boxOf(table);
        const header = head();
        if (box && header) return watchStickyHeader(box, header, cover);
    });
}

export function useScrollEdges(frame: () => HTMLElement | null | undefined, table: TableRef) {
    $effect(() => watchScrollEdges(frame(), boxOf(table)));
}
