// @vitest-environment jsdom
import { checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import en from '../lang/en.json';
import { wordsOf } from '../test/words';
import { recordTree } from './tree-rows';
import {
    drawnRows,
    treePlaceOf,
    treeRowsOf,
    treeSortable,
    treeSortableMessage,
    type TreeMoveDetails,
} from './tree-sortable';

const value = treeRowsOf(recordTree(['news', 'releases', 'tutorials'], { releases: 'news' }));
const markup = `<root>
    <item value="news"><handle value="news" label="News">=</handle></item>
    <item value="releases"><handle value="releases" label="Releases">=</handle></item>
    <item value="tutorials"><handle value="tutorials" label="Tutorials">=</handle></item>
</root>`;

const sent = (moves: ReturnType<typeof vi.fn>) =>
    moves.mock.calls.map(([, { key, parent, index }]) => ({ key, parent, index }));

describe('treeSortable', () => {
    it('moves a row with what is under it, and under another with Right', async () => {
        const onValueChange = vi.fn();
        const view = mount(treeSortable, { value, onValueChange }, markup);
        try {
            view.part('handle', 'tutorials')!.focus();
            await view.keys('Space', 'ArrowRight');
            expect(view.part('item', 'tutorials')!.hasAttribute('data-moving')).toBe(true);
            await view.keys('Space');
            expect(sent(onValueChange)).toEqual([{ key: 'tutorials', parent: 'news', index: 1 }]);
        } finally {
            view.unmount();
        }
    });

    it('goes no deeper than the most levels, with the levels under the row', async () => {
        const onValueChange = vi.fn();
        const view = mount(treeSortable, { value, onValueChange, maxDepth: 1 }, markup);
        try {
            view.part('handle', 'tutorials')!.focus();
            await view.keys('Space', 'ArrowRight', 'Space');
            expect(onValueChange).not.toHaveBeenCalled();
        } finally {
            view.unmount();
        }
    });

    it('moves a row by a press alone, where one may go', () => {
        const onValueChange = vi.fn();
        const buttons = markup.replace('Tutorials">=</handle>', '$&<move value="tutorials" to="in">Under</move>');
        const view = mount(treeSortable, { value, onValueChange }, buttons);
        try {
            view.part('move', 'tutorials')!.click();
            expect(sent(onValueChange)).toEqual([{ key: 'tutorials', parent: 'news', index: 1 }]);
            // It has no row beside it there.
            view.part('move', 'tutorials')!.click();
            expect(onValueChange).toHaveBeenCalledTimes(1);
        } finally {
            view.unmount();
        }
    });

    it('puts back a move that its owner cancels', async () => {
        const onValueChange = vi.fn((_: unknown, details: TreeMoveDetails) => details.cancel());
        const view = mount(treeSortable, { value, onValueChange }, markup);
        try {
            view.part('handle', 'tutorials')!.focus();
            await view.keys('Space', 'ArrowUp', 'Space');
            expect(onValueChange).toHaveBeenCalledTimes(1);
            expect(view.state.moving).toBeNull();
        } finally {
            view.unmount();
        }
    });

    it('declares its handle a button, with no style of its own, and renders on the server', () => {
        const html = checkServer(treeSortable, { value }, markup);
        expect(html).toContain('type="button"');
        expect(html).not.toContain('style=');
    });
});

it('tells a screen reader where the row is', () => {
    const say = treeSortableMessage(wordsOf(en));
    const at = { key: 'web', label: 'Web', level: 2, position: 1, total: 3 };
    expect(say({ ...at, type: 'move', parent: 'News' })).toBe('Web, under News, position 1 of 3');
    expect(say({ ...at, type: 'drop', parent: undefined })).toBe('Dropped Web, at the top level, position 1 of 3');
});

it('draws no row of a closed branch but the one that moves', () => {
    const closed = new Set(['news']);
    expect(drawnRows(value, closed, []).map((row) => row.key)).toEqual(['news', 'tutorials']);
    expect(drawnRows(value, closed, ['releases']).map((row) => row.key)).toEqual(['news', 'releases', 'tutorials']);
});

describe('treePlaceOf', () => {
    // news > (releases > rust, tips), tutorials, opinion
    const rows = [
        { key: 'news', depth: 0 },
        { key: 'releases', depth: 1 },
        { key: 'rust', depth: 2 },
        { key: 'tips', depth: 1 },
        { key: 'tutorials', depth: 0 },
        { key: 'opinion', depth: 0 },
    ];

    it.each([
        ['tutorials', 'up', { before: 'news', depth: 0 }],
        ['news', 'down', { before: 'opinion', depth: 0 }],
        ['tutorials', 'down', { before: null, depth: 0 }],
        ['releases', 'down', { before: 'tutorials', depth: 1 }],
        ['tutorials', 'in', { before: 'opinion', depth: 1, around: 'news' }],
        ['tips', 'in', { before: 'tutorials', depth: 2, around: 'releases' }],
        ['releases', 'out', { before: 'tutorials', depth: 0, around: 'news' }],
        ['rust', 'out', { before: 'tips', depth: 1, around: 'releases' }],
    ] as const)('takes %s %s past what is beside it', (key, to, place) => {
        expect(treePlaceOf(rows, key, to)).toEqual(place);
    });

    it.each([
        ['news', 'up'],
        ['opinion', 'down'],
        ['tips', 'down'],
        ['releases', 'in'],
        ['news', 'out'],
        ['gone', 'up'],
    ] as const)('has no place for %s %s', (key, to) => {
        expect(treePlaceOf(rows, key, to)).toBeUndefined();
    });

    it('goes no deeper than the most levels, with what is under the row', () => {
        expect(treePlaceOf(rows, 'opinion', 'in', 1)).toMatchObject({ around: 'tutorials' });
        expect(treePlaceOf([{ key: 'top', depth: 0 }, ...rows], 'news', 'in', 2)).toBeUndefined();
    });
});
