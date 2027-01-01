import type { Action } from '@halogenhq/core';
import { actionKeyBinding, focusedRow, type ActionRun } from '@halogenhq/core/action-items';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context.svelte';
import { useKeyBindings } from '@/lib/use-key-bindings.svelte';

export function useActionKeyBindings(actions: () => Action[], shown: () => ActionRun) {
    const bindingOf = useActionBinding(shown);
    useKeyBindings(() =>
        actions()
            .filter((action) => shown().states[action.name] && action.keyBindings)
            .map(bindingOf),
    );
}

// `list` is the `data-halogen-table` that holds the rows, each with its record's key in `data-record-row`. One binding
// for each action serves them all, and runs what `runOn` gives for the row that has the focus.
export function useRowKeyBindings(
    actions: () => Action[],
    list: () => HTMLElement | null | undefined,
    runOn: (key: string) => ActionRun | null,
) {
    const bindingOf = useActionBinding(() => {
        const key = focusedRow(list());
        return key === undefined ? null : runOn(key);
    });
    useKeyBindings(() =>
        actions()
            .filter((action) => action.keyBindings)
            .map((action) => ({ ...bindingOf(action), onRow: true })),
    );
}

function useActionBinding(shown: () => ActionRun | null) {
    const panel = usePanel();
    const t = useTranslator();
    return (action: Action) => actionKeyBinding(action, shown, () => panel.current.path, t);
}
