<script setup lang="ts">
import type { NavigationBadge } from '@halogenhq/core';
import StatusBadge from '@/components/patterns/status-badge.vue';

const { badge } = defineProps<{ badge: NavigationBadge }>();
</script>

<template>
    <StatusBadge :color="badge.color ?? 'primary'" class="ms-auto">{{ badge.label }}</StatusBadge>
</template>
