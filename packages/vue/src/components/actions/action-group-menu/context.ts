import type { ActionGroup, RecordActionState } from '@halogenhq/core';
import type { MenuController } from '@ui-sdk/vue/menu';
import type { InjectionKey } from 'vue';

export interface ActionGroupMenuProps {
    group: ActionGroup;
    states: Record<string, RecordActionState>;
    running?: string;
    joined?: boolean;
    // A place that is a line of text, as a record's card, keeps the triggers that high.
    inline?: boolean;
    // The key of the row that the group is on, which a menu that the rows share shows, and the title of its record.
    row?: string;
    title?: string;
}

// The row that a shared menu shows, and the trigger that opened it there.
export type MenuTarget = { row: string; trigger: { readonly current: HTMLElement | null } };

export const SHARED_MENUS: InjectionKey<(group: ActionGroup) => MenuController<MenuTarget> | undefined> =
    Symbol('halogen-shared-menus');
