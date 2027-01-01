import type { Action } from '@halogenhq/core';
import { actionKeyBinding, focusedRow, headerKeyBindings, type ActionRun } from '@halogenhq/core/action-items';
import { toValue, type MaybeRefOrGetter } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { useKeyBindings } from '@/lib/use-key-bindings';

export function useActionKeyBindings(actions: MaybeRefOrGetter<Action[]>, shown: MaybeRefOrGetter<ActionRun>) {
    const bindingOf = useActionBinding(() => toValue(shown));
    useKeyBindings(() =>
        toValue(actions)
            .filter((action) => toValue(shown).states[action.name] && action.keyBindings)
            .map(bindingOf),
    );
}

// A page's header's: the command palette lists each, and the shortcut sheet those with a shortcut.
export function useHeaderKeyBindings(actions: MaybeRefOrGetter<Action[]>, shown: MaybeRefOrGetter<ActionRun>) {
    const panel = usePanel();
    const t = useTranslator();
    useKeyBindings(() =>
        headerKeyBindings(
            toValue(actions),
            () => toValue(shown),
            () => panel.value.path,
            t,
        ),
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
        const key = focusedRow(toValue(list));
        return key === undefined ? null : runOn(key);
    });
    useKeyBindings(() =>
        toValue(actions)
            .filter((action) => action.keyBindings)
            .map((action) => ({ ...bindingOf(action), onRow: true })),
    );
}

function useActionBinding(shown: () => ActionRun | null) {
    const panel = usePanel();
    const t = useTranslator();
    return (action: Action) => actionKeyBinding(action, shown, () => panel.value.path, t);
}
