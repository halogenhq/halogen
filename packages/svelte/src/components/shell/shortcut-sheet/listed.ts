import { type Translator, type KeyBinding, availableKeys } from '@halogenhq/core';
import { CARD_KEYS, CELL_KEYS, ROW_KEYS, TREE_KEYS } from '@halogenhq/core/rows';
import { shortcuts } from '@ui-sdk/svelte/shortcuts';

export type Listed = Pick<KeyBinding, 'id' | 'label' | 'keys' | 'onRow'>;

type RowsHave = { hasLinks: boolean; hasCells: boolean; hasBranches: boolean };

export function rowKeys(t: Translator, { hasLinks, hasCells, hasBranches }: RowsHave): Listed[] {
    return [
        { id: 'previous', label: t('shortcuts.row.previous'), keys: ROW_KEYS.previous },
        { id: 'next', label: t('shortcuts.row.next'), keys: ROW_KEYS.next },
        ...(hasLinks ? [{ id: 'open', label: t('shortcuts.row.open'), keys: ROW_KEYS.open }] : []),
        { id: 'select', label: t('shortcuts.row.select'), keys: ROW_KEYS.select },
        ...(hasCells ? [{ id: 'cell', label: t('shortcuts.row.cell'), keys: CELL_KEYS }] : []),
        ...(hasBranches
            ? [
                  { id: 'expand', label: t('shortcuts.row.expand'), keys: TREE_KEYS.open },
                  { id: 'collapse', label: t('shortcuts.row.collapse'), keys: TREE_KEYS.close },
              ]
            : []),
    ];
}

export function cardKeys(t: Translator, hasLinks: boolean): Listed[] {
    return [
        { id: 'previous', label: t('shortcuts.card.previous'), keys: CARD_KEYS.previous },
        { id: 'next', label: t('shortcuts.card.next'), keys: CARD_KEYS.next },
        { id: 'left', label: t('shortcuts.card.left'), keys: CARD_KEYS.left },
        { id: 'right', label: t('shortcuts.card.right'), keys: CARD_KEYS.right },
        ...(hasLinks ? [{ id: 'open', label: t('shortcuts.card.open'), keys: CARD_KEYS.open }] : []),
        { id: 'select', label: t('shortcuts.card.select'), keys: CARD_KEYS.select },
    ];
}

// The bindings that UI SDK would run at this moment, with the keys that the single-key setting leaves them.
export function runnable(bindings: KeyBinding[]): KeyBinding[] {
    const running = shortcuts.list();
    return bindings.flatMap((binding) => {
        const keys = availableKeys(binding.keys);
        const runs =
            keys !== '' &&
            binding.isEnabled?.() !== false &&
            running.some((shortcut) => shortcut.description === binding.label && shortcut.keys === keys);
        return runs ? [{ ...binding, keys }] : [];
    });
}
