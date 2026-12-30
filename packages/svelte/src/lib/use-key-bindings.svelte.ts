import { removeStorage, SINGLE_KEYS, writeJson, type KeyBinding, readSingleKeys, availableKeys } from '@halogenhq/core';
import { shortcuts } from '@ui-sdk/svelte/shortcuts';
import { onMount, untrack } from 'svelte';
import type { Current } from '@/lib/use-snapshot.svelte';

// In the order that the components declared them.
let registered = $state.raw(new Map<symbol, KeyBinding[]>());
const all = $derived([...registered.values()].flat());

function publish(id: symbol, bindings: KeyBinding[] | undefined) {
    const next = new Map(registered);
    if (bindings) next.set(id, bindings);
    else next.delete(id);
    registered = next;
}

// The single-key bindings drop out of a binding's keys while the user has turned them off. Each runs the latest `run`
// that `bindings` gives.
export function useKeyBindings(bindings: () => KeyBinding[]) {
    const id = Symbol('key-bindings');
    const signature = $derived(
        JSON.stringify(bindings().map(({ id, label, keys, onRow, isPanel }) => [id, label, keys, onRow, isPanel])),
    );
    const latest = () => untrack(bindings);
    $effect(() => {
        void signature;
        const held = latest().map((binding, index) => ({
            ...binding,
            run: () => latest()[index]?.run(),
            isEnabled: () => latest()[index]?.isEnabled?.() ?? true,
        }));
        const unregister = held.map((binding) =>
            // The keys are read on each press, so that the single-key preference applies at once.
            shortcuts.register(() => availableKeys(binding.keys), binding.run, {
                description: binding.label,
                when: binding.isEnabled,
            }),
        );
        untrack(() => publish(id, held));
        return () => {
            for (const stop of unregister) stop();
            publish(id, undefined);
        };
    });
}

export function useRegisteredKeyBindings(): Current<KeyBinding[]> {
    return {
        get current() {
            return all;
        },
    };
}

// Each once, though two of a page's lists may declare the same action.
export function pageKeyBindings(bindings: KeyBinding[]) {
    const seen = new Set<string>();
    return bindings.filter((binding) => !binding.isPanel && !seen.has(binding.id) && seen.add(binding.id));
}

// A user who speaks to the page or types by mistake turns the single-key shortcuts off (WCAG 2.1.4). It is a preference
// of the browser's user, as the theme is, which a logout keeps.
let singleKeys = $state(true);
let followed = false;

export function useSingleKeyShortcuts(): { current: boolean } {
    onMount(() => {
        if (followed) return;
        followed = true;
        singleKeys = readSingleKeys();
        window.addEventListener('storage', () => (singleKeys = readSingleKeys()));
    });
    return {
        get current() {
            return singleKeys;
        },
        set current(enabled) {
            if (enabled) removeStorage(SINGLE_KEYS);
            else writeJson(SINGLE_KEYS, 'off', 'text');
            singleKeys = enabled;
        },
    };
}
