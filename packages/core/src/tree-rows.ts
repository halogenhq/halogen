import { createTreeCollection, type TreeCollection } from '@ui-sdk/core';
import type { RecordParents, ResourceRecord } from './contract.gen';

export type RecordTree = {
    nodes: TreeCollection;
    // Records under a parent that the list doesn't hold.
    hidden: ReadonlySet<string>;
    // Those, and one of each loop that the data holds. They stand at the top, after the records without a parent.
    loose: ReadonlySet<string>;
};

// `keys` in the list's order, which is that of the records of one parent among themselves.
export function recordTree(keys: string[], parents: RecordParents): RecordTree {
    const listed = new Set(keys);
    const children = new Map<string, string[]>();
    const top: string[] = [];
    const hidden = new Set<string>();
    for (const key of keys) {
        const parent = Object.hasOwn(parents, key) ? parents[key] : undefined;
        if (parent === undefined) top.push(key);
        else if (parent === null || !listed.has(parent)) hidden.add(key);
        else {
            const under = children.get(parent);
            if (under) under.push(key);
            else children.set(parent, [key]);
        }
    }
    const loose = new Set(hidden);
    const nodes: { key: string; parent: string | null }[] = [];
    const seen = new Set<string>();
    const add = (root: string) => {
        const next = [{ key: root, parent: null as string | null }];
        for (let node = next.pop(); node; node = next.pop()) {
            if (seen.has(node.key)) continue;
            seen.add(node.key);
            nodes.push(node);
            const under = children.get(node.key) ?? [];
            for (let at = under.length - 1; at >= 0; at--) next.push({ key: under[at], parent: node.key });
        }
    };
    for (const key of [...top, ...hidden]) add(key);
    for (const key of keys) {
        if (seen.has(key)) continue;
        loose.add(key);
        add(key);
    }
    return { nodes: createTreeCollection(nodes), hidden, loose };
}

// The records in the tree's reading order.
export function inTreeOrder<R extends { data: ResourceRecord[] }>(records: R, keyName: string, tree: RecordTree): R {
    const byKey = new Map(records.data.map((record) => [String(record[keyName]), record]));
    return { ...records, data: tree.nodes.keys().map((key) => byKey.get(key)!) };
}

// What a row shows of its place, whose `level`, `position` and `size` count from 1 as ARIA does.
export type TreePlace = {
    level: number;
    position: number;
    size: number;
    isBranch: boolean;
    isOpen: boolean;
    isParentHidden: boolean;
};

export function treePlace({ nodes, hidden }: RecordTree, closed: ReadonlySet<string>, key: string): TreePlace {
    const { index, size } = nodes.position(key);
    return {
        level: nodes.level(key),
        position: index,
        size,
        isBranch: nodes.isBranch(key),
        isOpen: !closed.has(key),
        isParentHidden: hidden.has(key),
    };
}

// The keys of the rows that no closed branch holds.
export function openKeys({ nodes }: RecordTree, closed: ReadonlySet<string>): ReadonlySet<string> {
    return new Set(nodes.visible(nodes.keys().filter((key) => !closed.has(key))));
}

// As a move sends it: under `parent`, or at the top without one, before its child `before`, or last.
export type RecordMove = { key: string; parent: string | null; before: string | null };

// `index` is the place that the row took among the rows under `parent`. A loose row is no child that the server knows
// at the top.
export function recordMove(
    { nodes, loose }: RecordTree,
    { key, parent, index }: { key: string; parent: string | null; index: number },
): RecordMove {
    const others = nodes.children(parent).filter((other) => other !== key && !(parent === null && loose.has(other)));
    return { key, parent, before: others[index] ?? null };
}

// The list's props with `move` made. Only the order of the records under one parent counts, so one that goes last may
// go to the list's end.
export function withRecordMove<R extends { data: ResourceRecord[] }>(
    records: R,
    parents: RecordParents,
    keyName: string,
    { key, parent, before }: RecordMove,
): { records: R; recordParents: RecordParents } {
    const keyOf = (record: ResourceRecord) => String(record[keyName]);
    const moved = records.data.filter((record) => keyOf(record) === key);
    const data = records.data.filter((record) => keyOf(record) !== key);
    const at = before === null ? -1 : data.findIndex((record) => keyOf(record) === before);
    data.splice(at < 0 ? data.length : at, 0, ...moved);
    const { [key]: _, ...others } = parents;
    return { records: { ...records, data }, recordParents: parent === null ? others : { ...others, [key]: parent } };
}

export type RecordNesting = {
    tree: RecordTree;
    parents: RecordParents;
    closed: ReadonlySet<string>;
    // The rows that no closed branch holds.
    open: ReadonlySet<string>;
    place: (key: string) => TreePlace;
    toggle: (key: string, open: boolean) => void;
};
