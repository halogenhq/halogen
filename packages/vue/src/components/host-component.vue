<script setup lang="ts">
import { registeredElement } from '@halogenhq/core/registry';
import { h, type Component } from 'vue';
import AfterModuleOf from '@/components/after-module-of.vue';
import HostBoundary from '@/components/host-boundary.vue';
import HostElement from '@/components/host-element.vue';
import UnknownComponent from '@/components/unknown-component.vue';
import { hostComponent } from '@/lib/registry';
import { useIsHydrated } from '@/lib/use-hydrated';

// A component (`registerHalogenComponent`) or a custom element (`registerHalogenElement`), or a notice when no asset
// module registers it, its code fails to load or it throws. The server runs no asset module, so the browser draws all of
// them, and the server's page holds the `fallback` slot in their place, which shows too until the code has loaded.
const { name, props } = defineProps<{
    // The name that the host's asset module registers the component under.
    name: string;
    props: object;
}>();

const hydrated = useIsHydrated();

function componentOf(name: string): Component | undefined {
    return hostComponent(name, () => h(UnknownComponent, { name, isBroken: true }));
}
</script>

<template>
    <slot v-if="!hydrated" name="fallback" />
    <HostBoundary v-else :name="name">
        <AfterModuleOf :name="name">
            <HostElement v-if="registeredElement(name)" :name="name" :props="props">
                <template #fallback><slot name="fallback" /></template>
            </HostElement>
            <Suspense v-else-if="componentOf(name)">
                <component :is="componentOf(name)" v-bind="props" />
                <template #fallback><slot name="fallback" /></template>
            </Suspense>
            <UnknownComponent v-else :name="name" />
            <template #fallback><slot name="fallback" /></template>
        </AfterModuleOf>
    </HostBoundary>
</template>
