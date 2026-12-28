/** @module @internal */

// `@halogenhq/core/list-fields`: what a repeater's and a builder's items may do and are named.
import type { BuilderBlock, Repeater } from './contract.gen';
import type { FormValues } from './form-values';
import type { Translator } from './i18n';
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

export function itemLabel(item: FormValues, repeater: Repeater) {
    const value = repeater.itemLabel ? item[repeater.itemLabel] : undefined;
    return (typeof value === 'string' && !isBlankText(value)) || typeof value === 'number' ? String(value) : undefined;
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
