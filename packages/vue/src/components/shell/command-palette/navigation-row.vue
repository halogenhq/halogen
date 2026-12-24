<script setup lang="ts">
import type { NavigationItem } from '@halogenhq/core';
import { FileTextIcon } from '@lucide/vue';
import Icon from '@/components/icon.vue';
import CommandRow from '@/components/shell/command-row.vue';
import RowDetail from './row-detail.vue';
import RowTitle from './row-title.vue';

// `place` is the group or the item that holds it.
const { item, place } = defineProps<{ item: NavigationItem; place?: string }>();
</script>

<template>
    <CommandRow :value="`page:${item.url}`" :label="item.label" :keywords="place ? [place] : undefined">
        <Icon v-if="item.icon" :name="item.icon" />
        <FileTextIcon v-else />
        <RowTitle>{{ item.label }}</RowTitle>
        <RowDetail v-if="place">{{ place }}</RowDetail>
    </CommandRow>
</template>
