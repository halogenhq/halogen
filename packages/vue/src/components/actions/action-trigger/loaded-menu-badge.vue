<script setup lang="ts">
import type { Action } from '@halogenhq/core';
import { useActionBadge } from '@/lib/use-action-badge';
import MenuBadge from './menu-badge.vue';

const { action } = defineProps<{ action: Action }>();
const badge = useActionBadge(() => action);
</script>

<template>
    <MenuBadge v-if="badge" :badge="badge" />
</template>
