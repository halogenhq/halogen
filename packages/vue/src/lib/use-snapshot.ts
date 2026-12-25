import { sameItems } from '@halogenhq/core';
import { computed, onBeforeUnmount, onMounted, shallowRef, type ComputedRef } from 'vue';
import { isHydrating } from '@/lib/use-hydrated';

// What each of core's sessions is.
export type Source<Snapshot> = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => Snapshot;
};

// What each source held as the first component followed it, which is what the server drew of a page that it rendered.
const first = new WeakMap<object, unknown>();

// What `select` reads of the source, which changes once what it returns changes. A list that it builds counts as the
// same while its items are. The component follows the source once it has mounted, in the browser alone. A lazy
// part hydrates after the page around it, whose sessions may have changed since, so it starts from what the server drew.
export function useSnapshot<Snapshot, Selected>(
    source: Source<Snapshot>,
    select: (snapshot: Snapshot) => Selected,
): ComputedRef<Selected> {
    if (!first.has(source)) first.set(source, source.getSnapshot());
    const snapshot = shallowRef(isHydrating() ? (first.get(source) as Snapshot) : source.getSnapshot());
    const read = () => void (snapshot.value = source.getSnapshot());
    let stop: (() => void) | undefined;
    onMounted(() => {
        stop = source.subscribe(read);
        read();
    });
    onBeforeUnmount(() => stop?.());
    return computed((previous?: Selected) => {
        const next = select(snapshot.value);
        return isSame(previous, next) ? (previous as Selected) : next;
    });
}

function isSame(a: unknown, b: unknown) {
    return Array.isArray(a) && Array.isArray(b) ? sameItems(a, b) : Object.is(a, b);
}
