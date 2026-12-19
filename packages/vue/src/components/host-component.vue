<script setup lang="ts">
import { moduleLoading, registeredComponent, registeredElement } from '@halogenhq/core/registry';
import { h, shallowRef, watchPostEffect, type Component } from 'vue';
import HostElement from '@/components/host-element.vue';
import UnknownComponent from '@/components/unknown-component.vue';
import { usePanel } from '@/lib/panel-context';
import { hostComponent } from '@/lib/registry';
import { useIsHydrated } from '@/lib/use-hydrated';

// A component (`registerHalogenComponent`) or a custom element (`registerHalogenElement`), or a notice when no asset
// module registers it or its code fails to load. The server runs no asset module, so the browser draws all of them, and
// the server's page holds the `fallback` slot in their place, which shows too until the component's code has loaded.
const { name, props } = defineProps<{
    // The name that the host's asset module registers the component under.
    name: string;
    props: object;
}>();

const hydrated = useIsHydrated();
const panel = usePanel();

// Once the asset module that lists `name` has loaded, as when a partial reload brings a component that the page didn't
// show.
const settled = shallowRef(false);
watchPostEffect(() => {
    const loading =
        registeredElement(name) || registeredComponent(name)
            ? undefined
            : moduleLoading(name, panel.value.assetModules ?? []);
    settled.value = !loading;
    void loading?.then(() => (settled.value = true));
});

const Broken: Component = () => h(UnknownComponent, { name, isBroken: true });
</script>

<template>
    <slot v-if="!hydrated || !settled" name="fallback" />
    <HostElement v-else-if="registeredElement(name)" :name="name" :props="props">
        <template #fallback><slot name="fallback" /></template>
    </HostElement>
    <Suspense v-else-if="hostComponent(name, Broken)">
        <component :is="hostComponent(name, Broken)" v-bind="props" />
        <template #fallback><slot name="fallback" /></template>
    </Suspense>
    <UnknownComponent v-else :name="name" />
</template>
