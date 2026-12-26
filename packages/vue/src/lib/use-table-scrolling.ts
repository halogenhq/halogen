import { watchScrollEdges } from '@halogenhq/core';
import { watchPinnedOffsets, watchStickyHeader, watchTableFit } from '@halogenhq/core/table';
import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// How a list's table scrolls: sideways in its box, under its pinned columns and their shadows, and down the page under
// its header, which stays in view.

type TableRef = MaybeRefOrGetter<HTMLTableElement | null>;

// The registry's table scrolls in the container that it wraps itself in.
const boxOf = (table: TableRef) => toValue(table)?.parentElement ?? null;

// `key` names the pinned columns, whose change measures them anew.
export function usePinnedOffsets(table: TableRef, key: MaybeRefOrGetter<string>) {
    watchPostEffect((onCleanup) => {
        toValue(key);
        const box = boxOf(table);
        if (box) onCleanup(watchPinnedOffsets(box));
    });
}

// `key` names what the width comes from, whose change measures it anew, as the first action to show (`hasActions`) does.
export function useTableFit(table: TableRef, key: MaybeRefOrGetter<string>, hasActions: MaybeRefOrGetter<boolean>) {
    watchPostEffect((onCleanup) => {
        toValue(key);
        toValue(hasActions);
        const element = toValue(table);
        const box = boxOf(table);
        if (element && box) onCleanup(watchTableFit(box, element));
    });
}

export function useStickyHeader(
    table: TableRef,
    head: MaybeRefOrGetter<HTMLTableSectionElement | null>,
    cover: MaybeRefOrGetter<HTMLElement | null>,
) {
    watchPostEffect((onCleanup) => {
        const box = boxOf(table);
        const header = toValue(head);
        if (box && header) onCleanup(watchStickyHeader(box, header, () => toValue(cover)));
    });
}

export function useScrollEdges(frame: MaybeRefOrGetter<HTMLElement | null>, table: TableRef) {
    watchPostEffect((onCleanup) => {
        const stop = watchScrollEdges(toValue(frame), boxOf(table));
        if (stop) onCleanup(stop);
    });
}
