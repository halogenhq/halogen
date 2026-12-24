import { sameItems } from '@halogenhq/core';
import { untrack } from 'svelte';

// A value that a rune module follows, as `MediaQuery` of `svelte/reactivity` gives its own.
export type Current<T> = { readonly current: T };

// What each of core's sessions is.
export type Source<Snapshot> = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => Snapshot;
};

// What `select` reads of the source, which changes once what it returns changes. A list that it builds counts as the
// same while its items are. The component follows the source once it has mounted, in the browser alone.
export function useSnapshot<Snapshot, Selected>(
    source: Source<Snapshot>,
    select: (snapshot: Snapshot) => Selected,
): Current<Selected> {
    let snapshot = $state.raw(untrack(() => source.getSnapshot()));
    const read = () => (snapshot = source.getSnapshot());
    $effect(() =>
        untrack(() => {
            const stop = source.subscribe(read);
            read();
            return stop;
        }),
    );
    let last: { selected: Selected } | undefined;
    const selected = $derived.by(() => {
        const next = select(snapshot);
        last = { selected: last && isSame(last.selected, next) ? last.selected : next };
        return last.selected;
    });
    return {
        get current() {
            return selected;
        },
    };
}

function isSame(a: unknown, b: unknown) {
    return Array.isArray(a) && Array.isArray(b) ? sameItems(a, b) : Object.is(a, b);
}
