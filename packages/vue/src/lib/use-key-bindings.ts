import { readJson, removeStorage, SINGLE_KEYS, writeJson } from '@halogenhq/core';
import { shortcuts } from '@ui-sdk/vue/shortcuts';
import {
    computed,
    onBeforeUnmount,
    onMounted,
    readonly,
    ref,
    shallowRef,
    toValue,
    watch,
    type ComputedRef,
    type MaybeRefOrGetter,
    type Ref,
} from 'vue';

// The page offers it while the component that declares it is mounted.
export type KeyBinding = {
    // Such as an action's name. The shortcut sheet lists it once, however many components bind it.
    id: string;
    // As the shortcut sheet and the command palette name it.
    label: string;
    // In UI SDK's syntax, as the schema writes them: `mod+shift+p`, or several apart by spaces, `p mod+p`.
    keys: string;
    run: () => void;
    // Not while an action runs already, for example.
    isEnabled?: () => boolean;
    // It runs on the row that has the focus.
    onRow?: boolean;
    // The panel's own, such as the command palette's, rather than the page's.
    isPanel?: boolean;
};

// In the order that the components declared them.
const registered = shallowRef(new Map<symbol, KeyBinding[]>());
const all = computed(() => [...registered.value.values()].flat());

function publish(id: symbol, bindings: KeyBinding[] | undefined) {
    const next = new Map(registered.value);
    if (bindings) next.set(id, bindings);
    else next.delete(id);
    registered.value = next;
}

// The single-key bindings drop out of a binding's keys while the user has turned them off. Each runs the latest `run`
// that `bindings` gives.
export function useKeyBindings(bindings: MaybeRefOrGetter<KeyBinding[]>) {
    const id = Symbol('key-bindings');
    const signature = computed(() =>
        JSON.stringify(
            toValue(bindings).map(({ id, label, keys, onRow, isPanel }) => [id, label, keys, onRow, isPanel]),
        ),
    );
    const latest = () => toValue(bindings);
    let off: (() => void) | undefined;
    const register = () => {
        off?.();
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
        publish(id, held);
        off = () => {
            for (const stop of unregister) stop();
            publish(id, undefined);
        };
    };
    onMounted(() => watch(signature, register, { immediate: true }));
    onBeforeUnmount(() => off?.());
}

export function useRegisteredKeyBindings(): ComputedRef<KeyBinding[]> {
    return all;
}

// Each once, though two of a page's lists may declare the same action.
export function pageKeyBindings(bindings: KeyBinding[]) {
    const seen = new Set<string>();
    return bindings.filter((binding) => !binding.isPanel && !seen.has(binding.id) && seen.add(binding.id));
}

// A user who speaks to the page or types by mistake turns the single-key shortcuts off (WCAG 2.1.4). It is a preference
// of the browser's user, as the theme is, which a logout keeps.
const singleKeys = ref(true);
let followed = false;

function readSingleKeys() {
    return readJson(SINGLE_KEYS, 'text') !== 'off';
}

export function useSingleKeyShortcuts(): [Readonly<Ref<boolean>>, (enabled: boolean) => void] {
    onMounted(() => {
        if (followed) return;
        followed = true;
        singleKeys.value = readSingleKeys();
        window.addEventListener('storage', () => (singleKeys.value = readSingleKeys()));
    });
    const set = (enabled: boolean) => {
        if (enabled) removeStorage(SINGLE_KEYS);
        else writeJson(SINGLE_KEYS, 'off', 'text');
        singleKeys.value = enabled;
    };
    return [readonly(singleKeys), set];
}

// One character key without ⌘, Ctrl or Alt.
export function isSingleKey(binding: string) {
    const parts = binding.split('+');
    const key = parts.at(-1) ?? '';
    return !parts.includes('mod') && !parts.includes('alt') && !['enter', 'backspace', 'delete'].includes(key);
}

// Without the single-key ones while the user has turned them off.
export function availableKeys(keys: string) {
    if (readSingleKeys()) return keys;
    return keys
        .split(' ')
        .filter((binding) => !isSingleKey(binding))
        .join(' ');
}
