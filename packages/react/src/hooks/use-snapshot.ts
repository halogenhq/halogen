import { sameItems } from '@halogenhq/core';
import { useMemo, useSyncExternalStore, type ReactNode } from 'react';

// What each of core's sessions is.
type Source<Snapshot> = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => Snapshot;
};

// Draws the component again once what `select` returns changes. A list that it builds counts as the same while its
// items are.
export function useSnapshot<Snapshot, Selected>(
    source: Source<Snapshot>,
    select: (snapshot: Snapshot) => Selected,
): Selected {
    const read = useMemo(() => reader(source, select), [source, select]);
    return useSyncExternalStore(source.subscribe, read, read);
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

// `useSyncExternalStore` takes a snapshot that stays the same until the source changes.
function reader<Snapshot, Selected>(
    source: Source<Snapshot>,
    select: (snapshot: Snapshot) => Selected,
): () => Selected {
    let last: { snapshot: Snapshot; selected: Selected } | undefined;
    return () => {
        const snapshot = source.getSnapshot();
        if (last?.snapshot === snapshot) return last.selected;
        const selected = select(snapshot);
        last = { snapshot, selected: last && isSame(last.selected, selected) ? last.selected : selected };
        return last.selected;
    };
}

function isSame(a: unknown, b: unknown) {
    return Array.isArray(a) && Array.isArray(b) ? sameItems(a, b) : Object.is(a, b);
}
