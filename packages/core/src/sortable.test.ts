// @vitest-environment jsdom
import { checkServer, mount } from '@ui-sdk/core/testing';
import { describe, expect, it, vi } from 'vitest';
import { wordsOf } from '../test/words';
import { inOrder, sortable, sortableMessage } from './sortable';

const markup = `<root>
    <item value="a"><handle value="a">Doors</handle></item>
    <item value="b"><handle value="b">Keynote</handle></item>
    <item value="c"><handle value="c">Lunch</handle></item>
</root>`;

describe('sortable', () => {
    it('picks an item up from its handle, moves it with the arrows, and commits the order once, on the drop', async () => {
        const onValueChange = vi.fn();
        const view = mount(sortable, { value: ['a', 'b', 'c'], onValueChange }, markup);
        try {
            view.part('handle', 'a')!.focus();
            await view.keys('Space');
            expect(view.part('handle', 'a')!.getAttribute('aria-pressed')).toBe('true');
            expect(view.part('item', 'a')!.hasAttribute('data-moving')).toBe(true);
            await view.keys('ArrowDown', 'ArrowDown');
            expect(onValueChange).not.toHaveBeenCalled();
            await view.keys('Space');
            expect(onValueChange).toHaveBeenCalledExactlyOnceWith(['b', 'c', 'a'], expect.anything());
            expect(view.part('handle', 'a')!.getAttribute('aria-pressed')).toBe('false');
        } finally {
            view.unmount();
        }
    });

    it('puts the item back on Escape', async () => {
        const onValueChange = vi.fn();
        const view = mount(sortable, { value: ['a', 'b', 'c'], onValueChange }, markup);
        try {
            view.part('handle', 'b')!.focus();
            await view.keys('Enter', 'ArrowUp', 'Escape');
            expect(onValueChange).not.toHaveBeenCalled();
            expect(view.state.value).toEqual(['a', 'b', 'c']);
        } finally {
            view.unmount();
        }
    });

    it('moves an item by a press alone, one place each, and stops at the ends', async () => {
        const onValueChange = vi.fn();
        const buttons = `<root>
            <item value="a"><handle value="a" label="Doors">=</handle><move value="a" by="1">Down</move></item>
            <item value="b"><handle value="b" label="Keynote">=</handle><move value="b" by="-1">Up</move></item>
        </root>`;
        const view = mount(sortable, { value: ['a', 'b'], onValueChange }, buttons);
        try {
            view.part('move', 'a')!.click();
            expect(onValueChange).toHaveBeenLastCalledWith(['b', 'a'], expect.anything());
            await vi.waitFor(() =>
                expect(document.querySelector('[role=alert]')?.textContent).toBe('Dropped Doors at position 2 of 2.'),
            );
            view.part('move', 'a')!.click();
            view.part('move', 'b')!.click();
            expect(onValueChange).toHaveBeenCalledTimes(1);
        } finally {
            view.unmount();
        }
    });

    it('declares its handle a button, with no style of its own, and renders on the server', () => {
        const html = checkServer(sortable, { value: ['a', 'b', 'c'] }, markup);
        expect(html).toContain('type="button"');
        expect(html).not.toContain('style=');
    });

    // checkDirection presses the arrows without picking an item up, which moves nothing here, so the test does both.
    it('moves along a line by the reading direction, Left going forward right to left', async () => {
        const onValueChange = vi.fn();
        const view = mount(sortable, { value: ['a', 'b', 'c'], orientation: 'horizontal', onValueChange }, markup);
        try {
            view.root.dir = 'rtl';
            view.part('handle', 'a')!.focus();
            await view.keys('Space', 'ArrowLeft', 'Space');
            expect(onValueChange).toHaveBeenLastCalledWith(['b', 'a', 'c'], expect.anything());
        } finally {
            view.unmount();
        }
    });
});

describe('sortableMessage', () => {
    it("says each step of a move in the panel's words", () => {
        const say = sortableMessage(
            wordsOf({
                'forms.fields.sortable.grab': 'Picked up :label, :position of :total.',
                'forms.fields.sortable.drop': 'Dropped :label at :position of :total.',
            }),
        );
        const step = { key: 'b', label: 'Keynote', count: 1, position: 1, total: 3 };
        expect(say({ ...step, type: 'grab' })).toBe('Picked up Keynote, 1 of 3.');
        expect(say({ ...step, type: 'drop' })).toBe('Dropped Keynote at 1 of 3.');
    });
});

describe('inOrder', () => {
    it("puts a list's items in the order of their keys, and leaves out keys it doesn't hold", () => {
        expect(inOrder(['Doors', 'Keynote', 'Lunch'], ['a', 'b', 'c'], ['b', 'a', 'z', 'c'])).toEqual([
            'Keynote',
            'Doors',
            'Lunch',
        ]);
    });
});
