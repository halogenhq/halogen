import type { Action, ActionGroup, ActionItem, RecordActionState } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import type { MenuController } from '@ui-sdk/svelte/menu';

export type ActionGroupMenuProps = {
    group: ActionGroup;
    states: Record<string, RecordActionState>;
    running?: string;
    bulk?: boolean;
    joined?: boolean;
    // A place that is a line of text, as a record's card, keeps the triggers that high.
    inline?: boolean;
    // The key of the row that the group is on, which a menu that the rows share shows, and the title of its record.
    row?: string;
    title?: string;
    // A modal that the action opens returns the focus to `trigger`.
    onRun: (action: Action, trigger: HTMLElement | null) => void;
};

// The groups that each open a menu: the sections of a joined group, or the group itself.
export function menusOf(item: ActionItem): ActionGroup[] {
    if (!('group' in item)) return [];
    return item.buttonGroup ? item.group.flatMap(menusOf) : [item];
}

// The row that a shared menu shows, and the trigger that opened it there.
export type MenuTarget = { row: string; trigger: { readonly current: HTMLElement | null } };

export const SHARED_MENUS = Symbol('halogen-shared-menus');

export type SharedMenuOf = (group: ActionGroup) => MenuController<MenuTarget> | undefined;

// From the actions it holds, which keep their names wherever the section moves.
export function sectionKey(section: ActionGroup) {
    return actionsOf(section.group)
        .map((action) => action.name)
        .join(' ');
}
