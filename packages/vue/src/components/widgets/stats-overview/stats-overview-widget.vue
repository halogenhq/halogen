<script setup lang="ts">
import type { StatsOverview } from '@halogenhq/core';
import { computed } from 'vue';
import StatGrid from './stat-grid.vue';
import WidgetEmptyStateView from './widget-empty-state-view.vue';
import { StatsCard } from '@/components/widgets/widget-frame';

// One card, whose rules part its figures. An overview without figures shows its empty state, or nothing. A stat's range
// travels under the widget's name, as `audience-overview[range]=7d`, so a screen's overview, which reloads nothing,
// offers no picker.
const { name, prop, heading, headingAs, description } = defineProps<{
    data: StatsOverview;
    name?: string;
    prop?: string;
    heading?: string | null;
    headingAs?: 'h2' | 'h5';
    description?: string | null;
}>();

const header = computed(() => ({ heading, headingAs, description }));
const reload = computed(() => (name && prop ? { name, prop } : undefined));
</script>

<template>
    <StatsCard v-if="data.stats.length > 0" v-bind="header">
        <StatGrid :stats="data.stats" :reload="reload" :is-headed="!!heading" />
    </StatsCard>
    <StatsCard v-else-if="data.emptyState" v-bind="header">
        <div class="py-4"><WidgetEmptyStateView :state="data.emptyState" /></div>
    </StatsCard>
</template>
