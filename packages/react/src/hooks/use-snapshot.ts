import { sameItems } from '@halogenhq/core';
import { useMemo, useSyncExternalStore, type ReactNode } from 'react';

// What each of core's sessions is.
type Source<Snapshot> = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => Snapshot;
};

// What each source held as the first component that hydrates followed it, which is what the server drew. A page that the
// browser draws itself keeps none.
const first = new WeakMap<object, unknown>();

// Draws the component again once what `select` returns changes. A list that it builds counts as the same while its
// items are. A boundary hydrates after the page around it, whose sessions may have changed since, so it starts from what
// the server drew.
export function useSnapshot<Snapshot, Selected>(
    source: Source<Snapshot>,
    select: (snapshot: Snapshot) => Selected,
): Selected {
    const { read, readFirst } = useMemo(() => reader(source, select), [source, select]);
    return useSyncExternalStore(source.subscribe, read, readFirst);
}

// Draws its children alone.
export function WithSnapshot<Snapshot, Selected>({
    source,
    select,
    children,
}: {
    source: Source<Snapshot>;
    select: (snapshot: Snapshot) => Selected;
    children: (selected: Selected) => ReactNode;
}) {
    return children(useSnapshot(source, select));
}

function firstOf<Snapshot>(source: Source<Snapshot>): Snapshot {
    if (!first.has(source)) first.set(source, source.getSnapshot());
    return first.get(source) as Snapshot;
}

// `useSyncExternalStore` takes a snapshot that stays the same until the source changes.
function reader<Snapshot, Selected>(source: Source<Snapshot>, select: (snapshot: Snapshot) => Selected) {
    let last: { snapshot: Snapshot; selected: Selected } | undefined;
    const selectFrom = (snapshot: Snapshot): Selected => {
        if (last?.snapshot === snapshot) return last.selected;
        const selected = select(snapshot);
        last = { snapshot, selected: last && isSame(last.selected, selected) ? last.selected : selected };
        return last.selected;
    };
    return { read: () => selectFrom(source.getSnapshot()), readFirst: () => selectFrom(firstOf(source)) };
}

function isSame(a: unknown, b: unknown) {
    return Array.isArray(a) && Array.isArray(b) ? sameItems(a, b) : Object.is(a, b);
}
