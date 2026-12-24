// @vitest-environment jsdom
import { describe, expect, it } from 'vitest';
import { h, nextTick, ref } from 'vue';
import { useItemFocus } from '@/lib/use-item-focus';
import { render } from '@/test/render';

function list(given: string[]) {
    const keys = ref(given);
    let focus!: ReturnType<typeof useItemFocus>;
    render(() => {
        const root = ref<HTMLElement | null>(null);
        focus = useItemFocus(root, keys);
        return () =>
            h('div', { ref: root, tabindex: -1 }, [
                ...keys.value.map((key) =>
                    h('div', { key, 'data-item': '' }, [
                        h('button', { id: `${key}-delete` }, 'Delete'),
                        h('input', { id: `${key}-name` }),
                    ]),
                ),
                h('button', { id: 'add', 'data-item-add': '' }, 'Add'),
            ]);
    });
    return { keys, focus };
}

const focused = async () => {
    await nextTick();
    return document.activeElement?.id;
};

describe('useItemFocus', () => {
    it("focuses an added item's first field", async () => {
        const { keys, focus } = list(['a']);
        focus.focusAdded('b');
        keys.value = ['a', 'b'];
        expect(await focused()).toBe('b-name');
    });

    it('goes on to the next item after a delete, then the one before, then Add', async () => {
        const { keys, focus } = list(['a', 'b', 'c']);
        const remove = (index: number) => {
            focus.focusAfter(index);
            keys.value = keys.value.filter((_, at) => at !== index);
        };
        remove(1);
        expect(await focused()).toBe('c-delete');
        remove(1);
        expect(await focused()).toBe('a-delete');
        remove(0);
        expect(await focused()).toBe('add');
    });
});
