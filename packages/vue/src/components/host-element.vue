<script setup lang="ts">
import { HALOGEN_CHANGE, HALOGEN_LAYOUT, takesForm, type HalogenLayoutDetail } from '@halogenhq/core';
import { defineHalogenElement, registeredElement } from '@halogenhq/core/registry';
import { computed, shallowRef, watch } from 'vue';
import UnknownComponent from '@/components/unknown-component.vue';
import { useFormContext } from '@/lib/use-form-context';

// The element waits for its module to define it, with the `fallback` slot in its place, and renders as it would
// anywhere else: Vue sets the props as the element's properties before it connects, with a field's `id` as `controlId`,
// a page's `title` as `pageTitle` and a field's `ariaDescribedBy` as `describedBy`, since the element has properties of
// the first two names already and the last reads as a misspelt ARIA attribute. A field's `onChange` takes
// `halogen-change`, its `onBlur` the native `focusout`, and a page element's `halogen-layout` goes to `onLayout`, which
// passes it to the panel's layout. A layout element's children render in its light DOM, each under its slot.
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
    const { id, title, ariaDescribedBy, onChange, onBlur, ...properties } = props as Record<string, unknown>;
    const all: Record<string, unknown> = Object.fromEntries(
        Object.entries(properties).map(([key, value]) => [`.${key}`, value]),
    );
    if (id !== undefined) all['.controlId'] = id;
    if (ariaDescribedBy !== undefined) all['.describedBy'] = ariaDescribedBy;
    if (title !== undefined) all['.pageTitle'] = title;
    if (form && tag.value && takesForm(tag.value)) all['.form'] = form;
    return all;
});

const listeners = computed(() => {
    const { onChange, onBlur } = props as Record<string, unknown>;
    const all: Record<string, (event: Event) => void> = {};
    if (typeof onChange === 'function') all[HALOGEN_CHANGE] = (event) => onChange((event as CustomEvent).detail);
    if (typeof onBlur === 'function') all.focusout = () => onBlur();
    if (onLayout) all[HALOGEN_LAYOUT] = (event) => onLayout((event as CustomEvent<HalogenLayoutDetail>).detail);
    return all;
});
</script>

<template>
    <UnknownComponent v-if="tag === null" :name="name" :is-broken="registeredElement(name) !== undefined" />
    <component :is="tag" v-else-if="tag" v-bind="bound" v-on="listeners"><slot /></component>
    <slot v-else name="fallback" />
</template>
