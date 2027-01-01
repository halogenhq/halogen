import { availableKeys, readSingleKeys, subscribeToSingleKeys, type Action, type KeyBinding } from '@halogenhq/core';
import { actionKeyBinding, focusedRow, headerKeyBindings, type ActionRun } from '@halogenhq/core/action-items';
import { shortcuts } from '@ui-sdk/react/shortcuts';
import { useEffect, useId, useRef, useSyncExternalStore, type RefObject } from 'react';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

const registered = new Map<string, KeyBinding[]>();
const listeners = new Set<() => void>();
const none: KeyBinding[] = [];
let snapshot = none;

function publish() {
    snapshot = [...registered.values()].flat();
    for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
    listeners.add(listener);
    return () => listeners.delete(listener);
}

// The single-key bindings drop out of a binding's keys while the user has turned them off. Each runs its latest `run`.
export function useKeyBindings(bindings: KeyBinding[]) {
    const id = useId();
    const latest = useRef(bindings);
    useEffect(() => {
        latest.current = bindings;
    });
    const signature = JSON.stringify(
        bindings.map(({ id, label, keys, onRow, isPanel }) => [id, label, keys, onRow, isPanel]),
    );
    useEffect(() => {
        const held = latest.current.map((binding, index) => ({
            ...binding,
            run: () => latest.current[index]?.run(),
            isEnabled: () => latest.current[index]?.isEnabled?.() ?? true,
        }));
        const unregister = held.flatMap((binding) =>
            // The keys are read on each press, so that the single-key preference applies at once.
            binding.keys
                ? shortcuts.register(() => availableKeys(binding.keys), binding.run, {
                      description: binding.label,
                      when: binding.isEnabled,
                  })
                : [],
        );
        registered.set(id, held);
        publish();
        return () => {
            for (const off of unregister) off();
            registered.delete(id);
            publish();
        };
    }, [id, signature]);
}

// In the order that the components declared them.
export function useRegisteredKeyBindings(): KeyBinding[] {
    return useSyncExternalStore(
        subscribe,
        () => snapshot,
        () => none,
    );
}

export function useActionKeyBindings(actions: Action[], shown: ActionRun) {
    const bindingOf = useActionBinding(() => shown);
    useKeyBindings(actions.filter((action) => shown.states[action.name] && action.keyBindings).map(bindingOf));
}

// A page's header's: the command palette lists each, and the shortcut sheet those with a shortcut.
export function useHeaderKeyBindings(actions: Action[], shown: ActionRun) {
    const panel = usePanel();
    const t = useTranslator();
    useKeyBindings(
        headerKeyBindings(
            actions,
            () => shown,
            () => panel.path,
            t,
        ),
    );
}

// `list` is the `data-halogen-table` that holds the rows, each with its record's key in `data-record-row`. One binding
// for each action serves them all, and runs what `runOn` gives for the row that has the focus.
export function useRowKeyBindings(
    actions: Action[],
    list: RefObject<HTMLElement | null>,
    runOn: (key: string) => ActionRun | null,
) {
    const bindingOf = useActionBinding(() => {
        const key = focusedRow(list.current);
        return key === undefined ? null : runOn(key);
    });
    useKeyBindings(
        actions.filter((action) => action.keyBindings).map((action) => ({ ...bindingOf(action), onRow: true })),
    );
}

function useActionBinding(shown: () => ActionRun | null) {
    const panel = usePanel();
    const t = useTranslator();
    return (action: Action) => actionKeyBinding(action, shown, () => panel.path, t);
}

export function useSingleKeyShortcuts(): boolean {
    return useSyncExternalStore(subscribeToSingleKeys, readSingleKeys, () => true);
}
