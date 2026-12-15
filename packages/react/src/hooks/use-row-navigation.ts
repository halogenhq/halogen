import { useEffect, useSyncExternalStore } from 'react';

// The tables on the page whose rows the keyboard moves along, which the shortcut sheet lists the keys of.
let mounted = 0;
const listeners = new Set<() => void>();

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

function publish(change: number) {
    mounted += change;
    for (const listener of listeners) listener();
}

export function useHasRowNavigation() {
    return useSyncExternalStore(
        subscribe,
        () => mounted > 0,
        () => false,
    );
}

export function useRowNavigation() {
    useEffect(() => {
        publish(1);
        return () => publish(-1);
    }, []);
}
