<script setup lang="ts">
import { moduleLoading, registeredComponent, registeredElement } from '@halogenhq/core/registry';
import { computed, shallowRef, watch } from 'vue';
import { usePanel } from '@/lib/panel-context';

// Its content once the asset module that lists `name` has loaded, as when a partial reload brings a component that the
// page didn't show, and the `fallback` slot until then.
const { name } = defineProps<{ name: string }>();
const panel = usePanel();

const loading = computed(() =>
    registeredElement(name) || registeredComponent(name)
        ? undefined
        : moduleLoading(name, panel.value.assetModules ?? []),
);
const settled = shallowRef<Promise<void>>();
watch(loading, (promise) => void promise?.then(() => (settled.value = promise)), { immediate: true });
</script>

<template>
    <slot v-if="!loading || settled === loading" />
    <slot v-else name="fallback" />
</template>
