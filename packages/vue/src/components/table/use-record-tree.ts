import type { RecordParents, Records, ResourceRecord } from '@halogenhq/core';
import { inTreeOrder, openKeys, recordTree, treePlace, type RecordTree, type TreePlace } from '@halogenhq/core/table';
import { computed, shallowRef, type ComputedRef } from 'vue';

export type RecordNesting = {
    tree: RecordTree;
    parents: RecordParents;
    closed: ReadonlySet<string>;
    // The rows that no closed branch holds.
    open: ReadonlySet<string>;
    place: (key: string) => TreePlace;
    toggle: (key: string, open: boolean) => void;
};

type Options = {
    records: () => Records;
    parents: () => RecordParents | null;
    key: (record: ResourceRecord) => string;
    keyName: () => string;
};

// The records in the order of their tree, and which of its branches show, all of them at first. Without `parents`, the
// records stay as they came.
export function useRecordTree({ records, parents, key, keyName }: Options): {
    ordered: ComputedRef<Records>;
    nesting: ComputedRef<RecordNesting | undefined>;
} {
    const closed = shallowRef<ReadonlySet<string>>(new Set());
    function toggle(key: string, open: boolean) {
        if (closed.value.has(key) !== open) return;
        const next = new Set(closed.value);
        if (open) next.delete(key);
        else next.add(key);
        closed.value = next;
    }
    const drawn = computed(() => {
        const held = parents();
        if (!held) return null;
        const tree = recordTree(records().data.map(key), held);
        return { tree, parents: held, ordered: inTreeOrder(records(), keyName(), tree) };
    });
    const nesting = computed(() => {
        if (!drawn.value) return undefined;
        const { tree, parents } = drawn.value;
        const shut = closed.value;
        return {
            tree,
            parents,
            closed: shut,
            open: openKeys(tree, shut),
            place: (key: string) => treePlace(tree, shut, key),
            toggle,
        };
    });
    return { ordered: computed(() => drawn.value?.ordered ?? records()), nesting };
}
