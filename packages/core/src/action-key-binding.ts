import { router } from '@inertiajs/core';
import { actionLabel } from './action-words';
import { builtinName } from './builtin-actions';
import type { Action, RecordActionState } from './contract.gen';
import type { Translator } from './i18n';
import type { KeyBinding } from './key-bindings';
import { onRecord } from './record-run';
import { isPanelUrl, isSafeUrl, pathOf } from './url';

export type ActionRun = {
    // By the action's name. One without a state isn't shown.
    states: Record<string, RecordActionState>;
    run: (action: Action, trigger: HTMLElement | null) => void;
    running: string | undefined;
};

// An action runs as its trigger would, opening its modal first or following its URL. `shown` answers as the keys are
// pressed, and `null` where the action runs on nothing.
export function actionKeyBinding(
    action: Action,
    shown: () => ActionRun | null,
    panelPath: () => string,
    t: Translator,
): KeyBinding {
    return {
        id: action.name,
        label: actionLabel(action, t),
        keys: action.keyBindings ?? '',
        isEnabled: () => {
            const on = shown();
            const state = on?.states[action.name];
            return !!state && !state.disabled && on?.running !== action.name;
        },
        run: () => {
            const on = shown();
            const url = on?.states[action.name]?.url;
            if (url && !action.inModal) follow(action, url, panelPath());
            else on?.run(action, focused());
        },
    };
}

// The actions that a page's header shows, named as on its buttons, one without a shortcut too. That one has an id of its
// own, as a list on the page may bind a shortcut to an action of the same name.
export function headerKeyBindings(
    actions: Action[],
    shown: () => ActionRun,
    panelPath: () => string,
    t: Translator,
): KeyBinding[] {
    return actions.flatMap((action) => {
        const state = shown().states[action.name];
        if (!state) return [];
        const label = actionLabel(onRecord(action, state), t);
        const binding = actionKeyBinding(action, shown, panelPath, t);
        return [{ ...binding, id: binding.keys ? binding.id : `header:${binding.id}`, label }];
    });
}

// The key of the row of `list` that has the focus. `list` is the `data-halogen-table` that holds the rows, each with its
// record's key in `data-record-row`.
export function focusedRow(list: HTMLElement | null | undefined): string | undefined {
    const row = document.activeElement?.closest<HTMLElement>('[data-record-row]');
    return row && row.closest('[data-halogen-table]') === list ? row.dataset.recordRow : undefined;
}

// As the action's trigger would, as a link.
function follow(action: Action, url: string, panelPath: string) {
    if (!isSafeUrl(url)) return;
    if (action.openUrlInNewTab) window.open(url, '_blank', 'noopener,noreferrer');
    else if (builtinName(action) || isPanelUrl(url, panelPath)) router.visit(pathOf(url));
    else window.location.assign(url);
}

// The focus returns to it once a modal that a shortcut opened closes.
function focused() {
    return document.activeElement instanceof HTMLElement ? document.activeElement : null;
}
