import type { RecordParents, Records } from '@halogenhq/core';
import {
    inTreeOrder,
    openKeys,
    recordTree,
    treePlace,
    type RecordTree,
    type RowRules,
    type TreePlace,
} from '@halogenhq/core/table';
import { useCallback, useMemo, useState } from 'react';

const NO_KEYS: ReadonlySet<string> = new Set();

export type RecordNesting = {
    tree: RecordTree;
    parents: RecordParents;
    closed: ReadonlySet<string>;
    // The rows that no closed branch holds.
    open: ReadonlySet<string>;
    place: (key: string) => TreePlace;
    toggle: (key: string, open: boolean) => void;
};

// The records in the order of their tree, and which of its branches show, all of them at first. Without `parents`, the
// records stay as they came.
export function useRecordTree(
    records: Records,
    parents: RecordParents | null,
    { key }: RowRules,
    keyName: string,
): { ordered: Records; nesting: RecordNesting | undefined } {
    const [closed, setClosed] = useState(NO_KEYS);
    const toggle = useCallback(
        (key: string, open: boolean) =>
            setClosed((current) => {
                if (current.has(key) !== open) return current;
                const next = new Set(current);
                if (open) next.delete(key);
                else next.add(key);
                return next;
            }),
        [],
    );
    const drawn = useMemo(() => {
        if (!parents) return null;
        const tree = recordTree(records.data.map(key), parents);
        return { tree, parents, ordered: inTreeOrder(records, keyName, tree) };
    }, [records, parents, key, keyName]);
    const nesting = useMemo(() => {
        if (!drawn) return undefined;
        const { tree, parents } = drawn;
        return {
            tree,
            parents,
            closed,
            open: openKeys(tree, closed),
            place: (key: string) => treePlace(tree, closed, key),
            toggle,
        };
    }, [drawn, closed, toggle]);
    return { ordered: drawn?.ordered ?? records, nesting };
}
