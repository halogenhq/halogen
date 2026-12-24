<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { useActionBadge } from '@/lib/use-action-badge';
import CountBadge from './count-badge.vue';

// A badge that loads after the page has the room of two digits from the start, so the trigger keeps its width as it comes.
const { action, inline } = defineProps<{ action: Action; inline: boolean }>();
const badge = useActionBadge(() => action);
</script>

<template>
    <CountBadge v-if="badge" :badge="badge" :inline="inline" :class="inline ? 'min-w-6' : undefined" />
    <span v-else-if="badge === undefined && inline" aria-hidden="true" class="h-4 w-6" />
</template>
