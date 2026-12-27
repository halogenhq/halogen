import { describe, expect, it } from 'vitest';
import type { ResourceRecord } from './contract.gen';
import { inTreeOrder, openKeys, recordMove, recordTree, treePlace, withRecordMove } from './tree-rows';

// Positions count under each parent, so the server's list mixes the branches.
const keys = ['news', 'releases', 'web', 'tutorials', 'industry', 'opinion'];
const parents = { releases: 'news', industry: 'news', web: 'tutorials' };
const records = { data: keys.map((slug) => ({ slug }) as unknown as ResourceRecord), total: 6 };
const slugs = (list: { data: ResourceRecord[] }) => list.data.map((record) => record.slug);

describe('recordTree', () => {
    it('reads each record under its parent, in the list’s order among those of one parent', () => {
        const tree = recordTree(keys, parents);
        const order = ['news', 'releases', 'industry', 'tutorials', 'web', 'opinion'];
        expect(tree.nodes.keys()).toEqual(order);
        expect(slugs(inTreeOrder(records, 'slug', tree))).toEqual(order);
        expect(treePlace(tree, new Set(['news']), 'news')).toEqual({
            level: 1,
            position: 1,
            size: 3,
            isBranch: true,
            isOpen: false,
            isParentHidden: false,
        });
        expect(treePlace(tree, new Set(), 'industry')).toMatchObject({ level: 2, position: 2, size: 2 });
    });

    it('stands a record at the top after the others, with what is under it, when the list lacks its parent', () => {
        const tree = recordTree(keys, { ...parents, news: null });
        expect(tree.nodes.keys()).toEqual(['tutorials', 'web', 'opinion', 'news', 'releases', 'industry']);
        expect(treePlace(tree, new Set(), 'news').isParentHidden).toBe(true);
        expect(recordTree(['a', 'b'], { b: 'gone' }).hidden).toEqual(new Set(['b']));
    });

    it('keeps every record of a loop', () => {
        const tree = recordTree(['a', 'b', 'c', 'd'], { a: 'b', b: 'a', c: 'c' });
        expect(tree.nodes.keys()).toEqual(['d', 'a', 'b', 'c']);
        expect(tree.loose).toEqual(new Set(['a', 'c']));
        expect(tree.hidden.size).toBe(0);
    });
});

it('leaves out what a closed branch holds', () => {
    expect([...openKeys(recordTree(keys, parents), new Set(['news']))]).toEqual([
        'news',
        'tutorials',
        'web',
        'opinion',
    ]);
});

describe('recordMove', () => {
    const tree = recordTree(keys, { ...parents, opinion: null });

    it('names the sibling that the record goes before', () => {
        expect(recordMove(tree, { key: 'web', parent: 'news', index: 1 })).toEqual({
            key: 'web',
            parent: 'news',
            before: 'industry',
        });
        expect(recordMove(tree, { key: 'releases', parent: 'news', index: 1 }).before).toBeNull();
    });

    it('names no record at the top that has a parent', () => {
        expect(recordMove(tree, { key: 'web', parent: null, index: 1 }).before).toBe('tutorials');
        expect(recordMove(tree, { key: 'web', parent: null, index: 2 }).before).toBeNull();
    });
});

describe('withRecordMove', () => {
    const after = (move: Parameters<typeof withRecordMove>[3]) => {
        const next = withRecordMove(records, parents, 'slug', move);
        expect(next.records.total).toBe(6);
        return recordTree(slugs(next.records) as string[], next.recordParents).nodes;
    };

    it('puts the record under another parent, before its child or last', () => {
        expect(after({ key: 'web', parent: 'news', before: 'releases' }).children('news')).toEqual([
            'web',
            'releases',
            'industry',
        ]);
        expect(after({ key: 'web', parent: 'news', before: null }).children('news')).toEqual([
            'releases',
            'industry',
            'web',
        ]);
    });

    it('takes a record out to the top', () => {
        expect(after({ key: 'industry', parent: null, before: 'tutorials' }).children(null)).toEqual([
            'news',
            'industry',
            'tutorials',
            'opinion',
        ]);
    });
});
