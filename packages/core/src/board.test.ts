// @vitest-environment jsdom
import { checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import { wordsOf } from '../test/words';
import type { Board, Filter, FilterValue } from './contract.gen';
import { EMPTY_OPTION } from './filters';
import {
    board,
    boardLanes,
    boardMessage,
    filteredLanes,
    leavesList,
    movedOrder,
    withMovedCard,
    type BoardMove,
} from './board';

const lists = { draft: ['a', 'b'], ready: ['c'] };

const markup = `<root>
    <column value="draft" label="Draft">
        <item value="a" label="Doors"><handle value="a">Move</handle></item>
        <item value="b" label="Keynote"><handle value="b">Move</handle></item>
    </column>
    <column value="ready" label="Ready">
        <item value="c" label="Lunch"><handle value="c">Move</handle></item>
    </column>
</root>`;

async function press(options: object, handle: string, ...keys: string[]) {
    const onMove = vi.fn();
    const view = mount(board, { value: lists, onMove, ...options }, markup);
    try {
        view.part('handle', handle)!.focus();
        await view.keys(...keys);
        return onMove.mock.calls.map(([move]) => move as BoardMove);
    } finally {
        view.unmount();
    }
}

describe('board', () => {
    it('moves a card to the next column from the keyboard, once it drops', async () => {
        const moves = await press({}, 'a', 'Space', 'ArrowRight', 'Space');
        expect(moves).toEqual([
            { key: 'a', from: 'draft', to: 'ready', index: 0, value: { draft: ['b'], ready: ['a', 'c'] } },
        ]);
    });

    it('changes places in a column only when the board keeps an order', async () => {
        const message = vi.fn(() => '');
        expect(await press({ message }, 'a', 'Space', 'ArrowDown', 'End', 'Space')).toEqual([]);
        expect(message.mock.calls.map(([{ type }]: any) => type)).toEqual(['grab', 'drop']);
        const [move] = await press({ ordered: true }, 'a', 'Space', 'ArrowDown', 'Space');
        expect(move).toMatchObject({ from: 'draft', to: 'draft', index: 1, value: { draft: ['b', 'a'] } });
    });

    it("counts a column's records that the board doesn't hold in its messages", async () => {
        const message = vi.fn(() => '');
        const view = mount(
            board,
            { value: lists, message },
            markup.replace('value="ready" label="Ready"', 'value="ready" label="Ready" unloaded="30"'),
        );
        view.part('handle', 'a')!.focus();
        await view.keys('Space', 'ArrowRight');
        expect(message).toHaveBeenLastCalledWith(expect.objectContaining({ list: 'Ready', position: 1, total: 32 }));
        view.unmount();
    });

    it('puts the card back on Escape, and renders on the server without a style', async () => {
        expect(await press({}, 'a', 'Enter', 'ArrowRight', 'Escape')).toEqual([]);
        expect(checkServer(board, { value: lists }, markup)).not.toContain('style=');
    });
});

describe('the cards of a board', () => {
    const cards = `<root>
        <column value="draft">
            <item value="a" column="draft" index="0"><a href="/a">Doors</a><handle value="a">Move</handle></item>
            <item value="b" column="draft" index="1"><a href="/b">Keynote</a><handle value="b">Move</handle></item>
        </column>
        <column value="review"></column>
        <column value="ready">
            <item value="c" column="ready" index="0"><a href="/c">Lunch</a><handle value="c">Move</handle></item>
            <item value="d" column="ready" index="1"><a href="/d">Drinks</a><handle value="d">Move</handle></item>
        </column>
    </root>`;
    const value = { draft: ['a', 'b'], review: [], ready: ['c', 'd'] };
    const show = (options: object = {}) => {
        const view = mount(board, { value, ...options }, cards);
        const item = (key: string) => view.part('item', key)!;
        const tops: Record<string, number> = { a: 0, b: 100, c: 0, d: 90 };
        for (const [key, top] of Object.entries(tops)) {
            vi.spyOn(item(key), 'getBoundingClientRect').mockReturnValue({ top } as DOMRect);
        }
        return { view, item };
    };

    it('move the focus in their column, and to the nearest one of the next column that has any', async () => {
        const { view, item } = show();
        item('a').focus();
        const steps = [
            ['ArrowUp', 'a'],
            ['ArrowDown', 'b'],
            ['ArrowDown', 'b'],
            ['ArrowRight', 'd'],
            ['ArrowRight', 'd'],
            ['Home', 'c'],
            ['End', 'd'],
            ['ArrowLeft', 'b'],
        ];
        for (const [key, to] of steps) {
            await view.keys(key);
            expect(document.activeElement, key).toBe(item(to));
        }
        view.unmount();
    });

    it('follow the screen right to left', async () => {
        const { view, item } = show();
        view.root.dir = 'rtl';
        item('a').focus();
        await view.keys('ArrowRight');
        expect(document.activeElement).toBe(item('a'));
        await view.keys('ArrowLeft');
        expect(document.activeElement).toBe(item('c'));
        view.unmount();
    });

    it('are one tab stop, with the controls of that card alone, those that come late too', async () => {
        const { view, item } = show();
        const stops = () =>
            [...view.root.querySelectorAll<HTMLElement>('a, button, [tabindex]')]
                .filter(({ tabIndex }) => tabIndex >= 0)
                .map((el) => el.textContent);
        await vi.waitFor(() => expect(stops()).toEqual(['DoorsMove', 'Doors', 'Move']));
        item('d').querySelector('a')!.focus();
        expect(stops()).toEqual(['DrinksMove', 'Drinks', 'Move']);
        item('a').append(Object.assign(document.createElement('button'), { textContent: 'Late' }));
        await vi.waitFor(() => expect(stops()).toHaveLength(3));
        item('a').focus();
        expect(stops()).toEqual(['DoorsMoveLate', 'Doors', 'Move', 'Late']);
        expect(item('a').querySelector('a')!.hasAttribute('tabindex')).toBe(false);
        view.unmount();
    });

    it('keep the arrows for a card that is picked up', async () => {
        const { view, item } = show();
        view.part('handle', 'a')!.focus();
        await view.keys('Space', 'ArrowRight', 'ArrowDown');
        expect(item('a').hasAttribute('data-moving')).toBe(true);
        expect(document.activeElement).toBe(view.part('handle', 'a'));
        await view.keys('Escape', 'ArrowDown');
        expect(document.activeElement).toBe(item('b'));
        view.unmount();
    });

    it('open with Enter, and are selected with Space or x', async () => {
        const onCardToggle = vi.fn();
        const { view, item } = show({ onCardToggle });
        const follow = vi.fn((event: Event) => event.preventDefault());
        for (const type of ['mousedown', 'mouseup', 'click'])
            item('b').querySelector('a')!.addEventListener(type, follow);
        item('b').focus();
        await view.keys('Space', 'x', 'Enter');
        expect(onCardToggle.mock.calls).toEqual([['b'], ['b']]);
        expect(follow.mock.calls.map(([event]) => event.type)).toEqual(['mousedown', 'mouseup', 'click']);
        view.unmount();
    });
});

const stages = { column: 'stage', columns: [{ value: 'draft', label: 'Draft', color: 'gray' as const }] };
const records = {
    data: [
        { id: 1, stage: 'draft' },
        { id: 2, stage: 'draft' },
        { id: 3, stage: 'ready' },
    ],
};

describe('boardLanes', () => {
    it("labels a column by its related record, then its value's declaration, and none for no value", () => {
        const lanes = boardLanes(stages, [
            { value: null, total: 1 },
            { value: 'draft', total: 2 },
            { value: '7', label: 'News', total: 0 },
        ]);
        expect(lanes.map(({ key, label, color }) => [key, label, color])).toEqual([
            ['', null, undefined],
            ['draft', 'Draft', 'gray'],
            ['7', 'News', undefined],
        ]);
    });
});

describe('filteredLanes', () => {
    const own = { column: 'stage' } as Board;
    const lanes = boardLanes(own, [
        { value: null, total: 1 },
        { value: 'draft', total: 2 },
        { value: 'ready', total: 3 },
    ]);
    const filters = [{ component: 'SelectFilter', name: 'stage', label: 'Stage' }] as Filter[];
    const kept = (values: Record<string, FilterValue>, all = filters) =>
        filteredLanes(lanes, own, all, values).map(({ key }) => key);

    it("leaves in the columns that the board's own filter keeps", () => {
        expect(kept({ stage: ['draft', EMPTY_OPTION] })).toEqual(['', 'draft']);
        expect(kept({ stage: 'ready' })).toEqual(['ready']);
        expect(kept({ author: '1' })).toEqual(['', 'draft', 'ready']);
        expect(kept({ stage: ['gone'] })).toEqual(['', 'draft', 'ready']);
        expect(kept({ stage: 'ready' }, [])).toEqual(['', 'draft', 'ready']);
    });
});

describe('withMovedCard', () => {
    it('writes the value, counts the columns and keeps the place that the card dropped in', () => {
        const move = { key: '1', from: 'draft', to: 'ready', index: 1, value: { draft: ['2'], ready: ['3', '1'] } };
        const boardColumns = [
            { value: 'draft', total: 2 },
            { value: 'ready', total: 1 },
        ];
        const moved = withMovedCard({ records, boardColumns }, stages, 'id', move);
        expect(moved.records.data).toEqual([
            { id: 2, stage: 'draft' },
            { id: 3, stage: 'ready' },
            { id: 1, stage: 'ready' },
        ]);
        expect(moved.boardColumns.map(({ total }) => total)).toEqual([1, 2]);
    });
});

describe('leavesList', () => {
    it('says that a moved card is gone only where the page holds its whole column', () => {
        const move = { key: '1', from: 'draft', to: 'ready', index: 0, value: {} };
        const leaves = (keys: number[], total: number) =>
            leavesList(
                {
                    records: { data: keys.map((id) => ({ id, stage: 'ready' })) },
                    boardColumns: [{ value: 'ready', total }],
                },
                stages,
                'id',
                move,
            );
        expect(leaves([], 0)).toBe(true);
        expect(leaves([3], 1)).toBe(true);
        expect(leaves([1, 3], 2)).toBe(false);
        expect(leaves([3], 9)).toBe(false);
    });
});

describe('movedOrder', () => {
    it('moves the record beside the card that it dropped next to, among every column', () => {
        const mixed = [{ id: 1 }, { id: 9 }, { id: 2 }, { id: 3 }];
        const order = (keys: string[], index: number) =>
            movedOrder(mixed, 'id', { key: '1', from: 'draft', to: 'draft', index, value: { draft: keys } });
        expect(order(['2', '1', '3'], 1)).toEqual(['9', '2', '1', '3']);
        expect(order(['2', '3', '1'], 2)).toEqual(['9', '2', '3', '1']);
    });
});

describe('boardMessage', () => {
    const words = wordsOf({
        'table.board.drop': 'Dropped :label in :column, :position of :total.',
        'table.board.drop_unordered': 'Dropped :label in :column, :total in it.',
    });
    const message = { type: 'drop', key: 'a', label: 'Doors', list: 'Ready', position: 1, total: 2 } as const;

    it("says a move in the panel's words, with its place only where the board keeps one", () => {
        expect(boardMessage(words, true)(message)).toBe('Dropped Doors in Ready, 1 of 2.');
        expect(boardMessage(words, false)(message)).toBe('Dropped Doors in Ready, 2 in it.');
    });
});
