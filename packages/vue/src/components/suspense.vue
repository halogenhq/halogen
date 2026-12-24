<script setup lang="ts">
import Loading from '@/components/loading.vue';
import PartBoundary from '@/components/part-boundary.vue';

// Every boundary of the renderer is this one, imported as `PartSuspense`, since a template reads `Suspense` as Vue's.
// Its fallback counts as loading (`whenLoaded`). `failed` shows in place of the notice of a part whose code didn't
// load, where a notice has no room.
defineSlots<{ default?: () => unknown; fallback?: () => unknown; failed?: () => unknown }>();
</script>

<template>
    <PartBoundary>
        <template v-if="$slots.failed" #failed><slot name="failed" /></template>
        <Suspense>
            <slot />
            <template #fallback>
                <Loading><slot name="fallback" /></Loading>
            </template>
        </Suspense>
    </PartBoundary>
</template>
