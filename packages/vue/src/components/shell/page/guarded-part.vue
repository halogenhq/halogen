<script setup lang="ts">
import type { VNode } from 'vue';
import ErrorBoundary from '@/components/error-boundary.vue';
import PartFailed from '@/components/part-failed.vue';

// What a page gives the layout, which goes on when the part fails as it draws.
const { part, resetKey } = defineProps<{ part: VNode; resetKey: string }>();
</script>

<template>
    <ErrorBoundary :reset-key="resetKey">
        <component :is="part" />
        <template #fallback="{ retry }"><PartFailed @retry="retry" /></template>
    </ErrorBoundary>
</template>
