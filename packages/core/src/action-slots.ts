import type { ActionLink } from './action-link';
import { actionsOf, linkedAction } from './action-run';
import { builtinName } from './builtin-actions';
import type { Action, ActionGroup, ActionItem, BuiltinActionName, RecordActionState } from './contract.gen';

// Which action ends the header, filled: with `auto`, the first that the schema fills with a colour; the built-in action
// of that name when the page shows it and the schema fills none; or none, beside a primary control of the page's own.
// `outlined` picks as `auto` does and leaves the fill to a form's Save, so that the action has one place on every page of
// its record.
export type PrimaryChoice = 'none' | 'auto' | 'outlined' | BuiltinActionName;

export type HeaderSlots = { primary?: Action; rest: ActionItem[]; folded: ActionGroup[]; destructive: Action[] };

export function groupKey(group: ActionGroup) {
    return `group:${actionsOf(group.group)
        .map((action) => action.name)
        .join(' ')}`;
}

// The groups that each open a menu: the sections of a joined group, or the group itself.
export function menusOf(item: ActionItem): ActionGroup[] {
    if (!('group' in item)) return [];
    return item.buttonGroup ? item.group.flatMap(menusOf) : [item];
}

export function isDestructive(action: Action): boolean {
    const builtin = builtinName(action);
    return action.color === 'danger' || builtin === 'delete' || builtin === 'force-delete';
}

// A group that sets nothing of its trigger would draw a second ellipsis beside the header's "More", so its actions join
// that menu as a section instead.
function isFolded(item: ActionItem): item is ActionGroup {
    if (!('group' in item)) return false;
    const { label, icon, view, tooltip, badge, color, buttonGroup } = item;
    return !label && !icon && !view && !tooltip && !badge && !color && !buttonGroup;
}

// The destructive actions go apart, at the end of the "More" menu, rather than beside the page's other actions (U8).
export function headerSlots(
    items: ActionItem[],
    isShown: (action: Action) => boolean,
    choice: PrimaryChoice,
): HeaderSlots {
    const shown = items.filter((item) => ('group' in item ? actionsOf(item.group).some(isShown) : isShown(item)));
    const destructive = shown.filter((item): item is Action => !('group' in item) && isDestructive(item));
    const candidates = shown.filter(
        (item): item is Action => !('group' in item) && !isDestructive(item) && (item.view ?? 'button') === 'button',
    );
    const primary =
        choice === 'none'
            ? undefined
            : (candidates.find((action) => !!action.color && !action.outlined) ??
              candidates.find((action) => builtinName(action) === choice));
    const folded = shown.filter(isFolded);
    const rest = shown.filter(
        (item) => item !== primary && !destructive.includes(item as Action) && !folded.includes(item as ActionGroup),
    );
    return { primary, rest, folded, destructive };
}

// A page's header keeps only the danger that an action declares, or that its record gives it: any other colour there
// would read as a state.
export function dangerOnly(item: ActionItem, states: Record<string, RecordActionState>): ActionItem {
    const declared = 'group' in item ? item.color : (states[item.name]?.color ?? item.color);
    const color = declared === 'danger' ? declared : undefined;
    return 'group' in item
        ? { ...item, color, group: item.group.map((member) => dangerOnly(member, states)) }
        : { ...item, color };
}

// The one of `actions`, of those that run on no record, that `link` names and the user may run.
export function linkedOnNone(link: ActionLink, actions: Action[], states: Record<string, RecordActionState>) {
    if (link.record !== null || link.records.length > 0) return undefined;
    const action = actions.find((action) => action.name === link.action);
    const state = action && states[action.name];
    return state && !state.disabled && state.url === undefined ? linkedAction(action) : undefined;
}

export type RowSlots = { primary?: ActionItem; menu?: ActionGroup };

// The row opens its record, so the built-in Edit and View go in the trailing menu, unless the table's rows open
// nothing. One action may show inline: the first that isn't a danger action, or a group that joins its buttons, so that
// a row never shows a destructive link.
export function rowSlots(items: ActionItem[], rowsOpenRecords: boolean): RowSlots {
    const primary = items.find((item) =>
        'group' in item
            ? item.buttonGroup === true
            : item.color !== 'danger' &&
              builtinName(item) !== 'delete' &&
              !(rowsOpenRecords && (builtinName(item) === 'edit' || builtinName(item) === 'view')),
    );
    const rest = items.filter((item) => item !== primary);
    if (rest.length === 0) return { primary };
    const [only] = rest;
    const menu = rest.length === 1 && 'group' in only && !only.buttonGroup ? only : { group: rest };
    return { primary, menu };
}

export function hasShownAction(item: ActionItem, states: Record<string, RecordActionState>) {
    return actionsOf([item]).some((action) => states[action.name]);
}
