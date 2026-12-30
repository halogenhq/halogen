import {
    builtinName,
    isPanelUrl,
    isSafeUrl,
    pathOf,
    type Action,
    type RecordActionState,
    type KeyBinding,
} from '@halogenhq/core';
import { actionLabel } from '@halogenhq/core/action-items';
import { router } from '@inertiajs/vue3';
import { toValue, type MaybeRefOrGetter } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useKeyBindings } from '@/lib/use-key-bindings';

export type ActionRun = {
    // By the action's name. One without a state isn't shown.
    states: Record<string, RecordActionState>;
    run: (action: Action, trigger: HTMLElement | null) => void;
    running: string | undefined;
};

export function useActionKeyBindings(actions: MaybeRefOrGetter<Action[]>, shown: MaybeRefOrGetter<ActionRun>) {
    const bindingOf = useActionBinding(() => toValue(shown));
    useKeyBindings(() =>
        toValue(actions)
            .filter((action) => toValue(shown).states[action.name] && action.keyBindings)
            .map(bindingOf),
    );
}

// `list` is the `data-halogen-table` that holds the rows, each with its record's key in `data-record-row`. One binding
// for each action serves them all, and runs what `runOn` gives for the row that has the focus.
export function useRowKeyBindings(
    actions: MaybeRefOrGetter<Action[]>,
    list: MaybeRefOrGetter<HTMLElement | null>,
    runOn: (key: string) => ActionRun | null,
) {
    const bindingOf = useActionBinding(() => {
        const row = document.activeElement?.closest<HTMLElement>('[data-record-row]');
        return row && row.closest('[data-halogen-table]') === toValue(list) ? runOn(row.dataset.recordRow!) : null;
    });
    useKeyBindings(() =>
        toValue(actions)
            .filter((action) => action.keyBindings)
            .map((action) => ({ ...bindingOf(action), onRow: true })),
    );
}

// An action runs as its trigger would, opening its modal first or following its URL.
function useActionBinding(shown: () => ActionRun | null) {
    const panel = usePanel();
    const t = useTranslator();
    return (action: Action): KeyBinding => ({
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
            if (url && !action.inModal) follow(action, url, panel.value.path);
            else on?.run(action, focused());
        },
    });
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
