import {
    builtinName,
    type Action,
    type ActionGroup,
    type ActionItem,
    type BuiltinActionName,
    type RecordActionState,
} from '@halogenhq/core';
import type { ActionLink } from '@halogenhq/core/action-link';
import { actionsOf, linkedAction } from '@halogenhq/core/action-run';

// Which action is filled: none, as on a form's page, whose Save is; the built-in action of that name when the page
// shows it and the schema fills no action with a colour; or with `auto`, the first that the schema fills.
export type PrimaryChoice = 'none' | 'auto' | BuiltinActionName;

export type HeaderSlots = { primary?: Action; rest: ActionItem[]; folded: ActionGroup[]; destructive: Action[] };

export type States = Record<string, RecordActionState>;

export function groupKey(group: ActionGroup) {
    return `group:${actionsOf(group.group)
        .map((action) => action.name)
        .join(' ')}`;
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
export function dangerOnly(item: ActionItem, states: States): ActionItem {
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
