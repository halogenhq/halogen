import { sameItems } from '@halogenhq/core';
import { onBeforeUnmount, onMounted, readonly, shallowRef, type Ref } from 'vue';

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
): Readonly<Ref<Selected>> {
    const selected = shallowRef(select(source.getSnapshot()));
    const read = () => {
        const next = select(source.getSnapshot());
        if (!isSame(selected.value, next)) selected.value = next;
    };
    let stop: (() => void) | undefined;
    onMounted(() => {
        stop = source.subscribe(read);
        read();
    });
    onBeforeUnmount(() => stop?.());
    return readonly(selected) as Readonly<Ref<Selected>>;
}

function isSame(a: unknown, b: unknown) {
    return Array.isArray(a) && Array.isArray(b) ? sameItems(a, b) : Object.is(a, b);
}
