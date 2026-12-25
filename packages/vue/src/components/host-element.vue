<script setup lang="ts">
import { bindElement, type HalogenLayoutDetail } from '@halogenhq/core';
import { defineHalogenElement, registeredElement } from '@halogenhq/core/registry';
import { computed, shallowRef, watch } from 'vue';
import UnknownComponent from '@/components/unknown-component.vue';
import { useFormContext } from '@/lib/use-form-context';

// The element waits for its module to define it, with the `fallback` slot in its place, and renders as it would
// anywhere else: Vue sets each key that starts with a dot as a property before the element connects. A page element's
// `halogen-layout` goes to `onLayout`, which passes it to the panel's layout. A layout element's children render in its
// light DOM, each under its slot.
const { name, props, onLayout } = defineProps<{
    // The name that the host's asset module registers the element under.
    name: string;
    // As a renderer's component of its kind gets them.
    props: object;
    onLayout?: (detail: HalogenLayoutDetail) => void;
}>();

const form = useFormContext();

// `undefined` while the module loads, and `null` when it defines no such element.
const tag = shallowRef<string | null>();

watch(
    () => name,
    (current) => {
        const element = registeredElement(current);
        if (element && customElements.get(element.tag)) {
            tag.value = element.tag;
            return;
        }
        tag.value = undefined;
        void defineHalogenElement(current).then((defined) => {
            if (current === name) tag.value = defined ?? null;
        });
    },
    { immediate: true },
);

const bound = computed(() => {
    const { properties, listeners } = bindElement(tag.value!, props, { form, onLayout });
    return {
        properties: Object.fromEntries(Object.entries(properties).map(([key, value]) => [`.${key}`, value])),
        listeners,
    };
});
</script>

<template>
    <UnknownComponent v-if="tag === null" :name="name" :is-broken="registeredElement(name) !== undefined" />
    <component :is="tag" v-else-if="tag" v-bind="bound.properties" v-on="bound.listeners"><slot /></component>
    <slot v-else name="fallback" />
</template>
