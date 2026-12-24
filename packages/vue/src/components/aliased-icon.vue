<script setup lang="ts">
import type { IconAlias } from '@halogenhq/core';
import type { LucideIcon } from '@lucide/vue';
import Icon from '@/components/icon.vue';
import { usePanel } from '@/lib/panel-context';

// The icon that the panel's `icons` gives the place, or `fallback`.
const { alias, fallback } = defineProps<{ alias: IconAlias; fallback: LucideIcon }>();
const panel = usePanel();
</script>

<template>
    <Icon v-if="panel.icons?.[alias]" :name="panel.icons[alias]" />
    <component :is="fallback" v-else />
</template>
