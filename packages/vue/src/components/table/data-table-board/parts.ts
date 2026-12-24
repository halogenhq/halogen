import { board, type BoardOptions } from '@halogenhq/core/board';
import { createParts, usePart, usePrimitive } from '@ui-sdk/vue/primitive';
import { defineComponent, type PropType, type SlotsType } from 'vue';

export const { Column, Item, Handle } = createParts(board, { column: 'div', item: 'div', handle: 'button' });

// The root also moves a card for the menu, through the instance that the parts share.
export const Root = defineComponent({
    name: 'BoardRoot',
    props: { options: { type: Object as PropType<BoardOptions>, required: true } },
    slots: Object as SlotsType<{ default: { state: { lists: Record<string, string[]> } } }>,
    setup(props, { expose }) {
        const handled = usePrimitive(board, () => props.options);
        expose({ move: (key: string, to: string) => handled.api.transfer.move(key, to, 0) });
        return usePart(handled, 'root', undefined, undefined, 'div');
    },
});
export type BoardRoot = { move: (key: string, to: string) => void };
