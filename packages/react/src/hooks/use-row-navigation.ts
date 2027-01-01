import { useEffect, useSyncExternalStore } from 'react';

type Kind = 'rows' | 'branches' | 'cells' | 'cards';

// The tables that the keyboard moves along, those of them with branches, the cells that the user types in, and the
// boards, which the shortcut sheet lists the keys of.
const mounted: Record<Kind, number> = { rows: 0, branches: 0, cells: 0, cards: 0 };
const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

function publish(kind: Kind, change: number) {
    mounted[kind] += change;
    for (const listener of listeners) listener();
}

export function useHasNavigation(kind: Kind) {
    return useSyncExternalStore(
        subscribe,
        () => mounted[kind] > 0,
        () => false,
    );
}

export function useNavigation(kind: Kind, isShown = true) {
    useEffect(() => {
        if (!isShown) return;
        publish(kind, 1);
        return () => publish(kind, -1);
    }, [kind, isShown]);
}
