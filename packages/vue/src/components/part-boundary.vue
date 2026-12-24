<script setup lang="ts">
import { PartLoadError } from '@halogenhq/core';
import ErrorBoundary from '@/components/error-boundary.vue';
import PartFailed from '@/components/part-failed.vue';

// A part whose code didn't load. Any other error goes on to the page's boundary.
defineSlots<{ default?: () => unknown; failed?: () => unknown }>();
const passes = (error: unknown) => !(error instanceof PartLoadError);
</script>

<template>
    <ErrorBoundary :passes="passes">
        <template #fallback="{ retry }">
            <slot v-if="$slots.failed" name="failed" />
            <PartFailed v-else @retry="retry" />
        </template>
        <slot />
    </ErrorBoundary>
</template>
