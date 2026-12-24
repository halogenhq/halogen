<script setup lang="ts">
import type { TableTab } from '@halogenhq/core';
import Icon from '@/components/icon.vue';

defineProps<{ tab: TableTab }>();
</script>

<template>
    <span class="flex max-w-full min-w-0 items-center gap-1.5">
        <Icon v-if="tab.icon" :name="tab.icon" aria-hidden="true" class="size-4 shrink-0 text-muted-foreground" />
        <span class="truncate">{{ tab.label }}</span>
    </span>
</template>
