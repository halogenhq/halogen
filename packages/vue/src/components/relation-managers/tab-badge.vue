<script setup lang="ts">
import type { NavigationBadge } from '@halogenhq/core';
import StatusBadge from '@/components/patterns/status-badge.vue';
import { NameTip } from '@/components/patterns/tip';

// Says what the badge counts for assistive technology.
const { badge } = defineProps<{ badge: NavigationBadge }>();
</script>

<template>
    <NameTip v-if="badge.tooltip" :name="`${badge.label} ${badge.tooltip}`">
        <template #render="{ props, children }">
            <StatusBadge :color="badge.color ?? undefined" v-bind="{ ...props, role: 'img' }">
                <component :is="children" />
            </StatusBadge>
        </template>
        {{ badge.label }}
    </NameTip>
    <StatusBadge v-else :color="badge.color ?? undefined">{{ badge.label }}</StatusBadge>
</template>
