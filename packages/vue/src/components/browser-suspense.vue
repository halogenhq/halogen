<script setup lang="ts">
import Loading from '@/components/loading.vue';
import PartSuspense from '@/components/suspense.vue';
import { useIsHydrated } from '@/lib/use-hydrated';

// For what only a browser draws, such as an editor: the server's page holds `fallback` in its place, and loads none of
// its code.
defineSlots<{ default?: () => unknown; fallback?: () => unknown; failed?: () => unknown }>();
const hydrated = useIsHydrated();
</script>

<template>
    <PartSuspense v-if="hydrated">
        <slot />
        <template #fallback><slot name="fallback" /></template>
        <template v-if="$slots.failed" #failed><slot name="failed" /></template>
    </PartSuspense>
    <Loading v-else><slot name="fallback" /></Loading>
</template>
