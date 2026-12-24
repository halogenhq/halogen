// @vitest-environment jsdom
import { tick } from 'svelte';
import { describe, expect, it } from 'vitest';
import { useItemFocus } from '@/lib/use-item-focus.svelte';
import { run } from '@/test/render';

function list(given: string[]) {
    let keys = $state(given);
    const root = document.createElement('div');
    root.tabIndex = -1;
    const draw = () => {
        const items = keys.map(
            (key) => `<div data-item><button id="${key}-delete">Delete</button><input id="${key}-name" /></div>`,
        );
        root.innerHTML = `${items.join('')}<button id="add" data-item-add>Add</button>`;
    };
    draw();
    document.body.replaceChildren(root);
    const { result } = run(() =>
        useItemFocus(
            () => root,
            () => keys,
        ),
    );
    const show = (next: string[]) => {
        keys = next;
        draw();
    };
    return { keys: () => keys, show, focus: result };
}

const focused = async () => {
    await tick();
    return document.activeElement?.id;
};

describe('useItemFocus', () => {
    it("focuses an added item's first field", async () => {
        const { show, focus } = list(['a']);
        focus.focusAdded('b');
        show(['a', 'b']);
        expect(await focused()).toBe('b-name');
    });

    it('goes on to the next item after a delete, then the one before, then Add', async () => {
        const { keys, show, focus } = list(['a', 'b', 'c']);
        const remove = (index: number) => {
            focus.focusAfter(index);
            show(keys().filter((_, at) => at !== index));
        };
        remove(1);
        expect(await focused()).toBe('c-delete');
        remove(1);
        expect(await focused()).toBe('a-delete');
        remove(0);
        expect(await focused()).toBe('add');
    });
});
