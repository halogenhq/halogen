import type { RecordParents, Records, ResourceRecord } from '@halogenhq/core';
import { inTreeOrder, openKeys, recordTree, treePlace, type RecordTree, type TreePlace } from '@halogenhq/core/table';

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
    readonly records: Records;
    readonly parents: RecordParents | null;
    key: (record: ResourceRecord) => string;
    readonly keyName: string;
};

// The records in the order of their tree, and which of its branches show, all of them at first. Without `parents`, the
// records stay as they came.
export function useRecordTree(options: Options): {
    readonly ordered: Records;
    readonly nesting: RecordNesting | undefined;
} {
    let closed = $state.raw<ReadonlySet<string>>(new Set());
    function toggle(key: string, open: boolean) {
        if (closed.has(key) !== open) return;
        const next = new Set(closed);
        if (open) next.delete(key);
        else next.add(key);
        closed = next;
    }
    const drawn = $derived.by(() => {
        const { records, parents } = options;
        if (!parents) return null;
        const tree = recordTree(records.data.map(options.key), parents);
        return { tree, parents, ordered: inTreeOrder(records, options.keyName, tree) };
    });
    const nesting = $derived.by(() => {
        if (!drawn) return undefined;
        const { tree, parents } = drawn;
        const shut = closed;
        return {
            tree,
            parents,
            closed: shut,
            open: openKeys(tree, shut),
            place: (key: string) => treePlace(tree, shut, key),
            toggle,
        };
    });
    return {
        get ordered() {
            return drawn?.ordered ?? options.records;
        },
        get nesting() {
            return nesting;
        },
    };
}
