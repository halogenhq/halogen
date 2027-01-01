import { availableKeys, readSingleKeys, subscribeToSingleKeys, type KeyBinding } from '@halogenhq/core';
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
        const unregister = held.flatMap((binding) =>
            // The keys are read on each press, so that the single-key preference applies at once.
            binding.keys
                ? shortcuts.register(() => availableKeys(binding.keys), binding.run, {
                      description: binding.label,
                      when: binding.isEnabled,
                  })
                : [],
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

const singleKeys = ref(true);
let followed = false;

// What the server drew until the first component that reads it mounts.
export function useSingleKeyShortcuts(): Readonly<Ref<boolean>> {
    onMounted(() => {
        if (followed) return;
        followed = true;
        const read = () => void (singleKeys.value = readSingleKeys());
        read();
        subscribeToSingleKeys(read);
    });
    return readonly(singleKeys);
}
