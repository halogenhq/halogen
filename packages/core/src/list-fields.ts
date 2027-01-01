/** @module @internal */

// `@halogenhq/core/list-fields`: what a repeater's and a builder's items may do and are named.
import { shownFields } from './components';
import type { Alignment, BuilderBlock, Repeater, RepeaterColumn } from './contract.gen';
import { valueText } from './field-text';
import type { FormSnapshot } from './form-store';
import type { FormValues } from './form-values';
import type { Locale, Translator } from './i18n';
import { isObject } from './json';
import { isBlankText } from './whitespace';

// By the list's options, its lock and whether it is full.
export type ListAbilities = {
    add: boolean;
    delete: boolean;
    reorder: boolean;
    buttons: boolean;
    clone: boolean;
};

export function listAbilities(
    component: {
        withoutAdding?: boolean;
        withoutDeleting?: boolean;
        withoutReordering?: boolean;
        withoutReorderingButtons?: boolean;
        cloneable?: boolean;
    },
    disabled: boolean,
    full: boolean,
): ListAbilities {
    const reorder = !disabled && !component.withoutReordering;
    return {
        add: !disabled && !component.withoutAdding && !full,
        delete: !disabled && !component.withoutDeleting,
        reorder,
        buttons: reorder && !component.withoutReorderingButtons,
        clone: !disabled && !!component.cloneable && !full,
    };
}

export function itemLabel(item: FormValues, repeater: Repeater, locale: Locale) {
    const value = repeater.itemLabel ? item[repeater.itemLabel] : undefined;
    if ((typeof value !== 'string' || isBlankText(value)) && typeof value !== 'number') return;
    const field = shownFields(repeater.children).find(({ name }) => name === repeater.itemLabel);
    return valueText(field, value, locale) ?? String(value);
}

// An item without its label yet is "Item 3", which already holds its number, so only a label takes one.
export function itemHeading({ itemNumbers }: Repeater, index: number, label: string | undefined, t: Translator) {
    if (label === undefined) return t('forms.fields.repeater.item', { position: index + 1 });
    return itemNumbers ? t('forms.fields.repeater.numbered', { position: index + 1, label }) : label;
}

type BlockGroup = { heading?: string; blocks: BuilderBlock[] };

// In the order that the groups first come, the types of no group first.
export function blockGroups(blocks: BuilderBlock[]): BlockGroup[] {
    const groups: BlockGroup[] = [{ blocks: [] }];
    for (const block of blocks) {
        const heading = block.group ?? undefined;
        let group = groups.find((candidate) => candidate.heading === heading);
        if (!group) {
            group = { heading, blocks: [] };
            groups.push(group);
        }
        group.blocks.push(block);
    }
    return groups.filter((group) => group.blocks.length > 0);
}

// A column's width is its minimum too, so that a narrow form scrolls the table sideways rather than squeeze a column's
// control. A column without one gives its room to the buttons of the row: the menu of moves and each extra action.
export function columnSize({ width }: RepeaterColumn, { extraItemActions = [] }: Repeater, { buttons }: ListAbilities) {
    if (width) return { width, minWidth: width };
    const taken = 8 * (Number(buttons) + extraItemActions.length);
    return { minWidth: `calc(var(--spacing) * ${Math.max(24, 48 - taken)})` };
}

// A text is aligned within its input, and a toggle or a checkbox within the cell. Stacked, each follows its label.
export const CELL_ALIGNMENTS: Record<Alignment, string> = {
    start: '',
    center: '@xl/rows:text-center @xl/rows:[&_input]:text-center @xl/rows:[&_[data-orientation=horizontal]]:justify-center @xl/rows:[&_[data-slot=field-content]]:flex-none',
    end: '@xl/rows:text-end @xl/rows:[&_input]:text-end @xl/rows:[&_[data-orientation=horizontal]]:justify-end @xl/rows:[&_[data-slot=field-content]]:flex-none',
};

export type ListEdits<T> = {
    // Answers the item's key.
    insert: (index: number, item: T) => string;
    // `heading` names the item in the toast that offers it back.
    remove: (index: number, heading: string) => void;
    // `order` is a move's order of the items' keys.
    reorder: (order: string[]) => void;
};

export function itemsOf({ values }: Pick<FormSnapshot, 'values'>, name: string): unknown[] {
    const value = values[name];
    return Array.isArray(value) ? value : [];
}

// A builder's item names the type of its block.
export function blockType(item: unknown): string {
    return isObject(item) ? String(item.type ?? '') : '';
}

let lastKey = 0;

export function newItemKey(): string {
    lastKey += 1;
    return `item-${lastKey}`;
}

export function insertAt<T>(list: T[], index: number, value: T): T[] {
    return [...list.slice(0, index), value, ...list.slice(index)];
}

export function removeAt<T>(list: T[], index: number): T[] {
    return list.filter((_, at) => at !== index);
}
