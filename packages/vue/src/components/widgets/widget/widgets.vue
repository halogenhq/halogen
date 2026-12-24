<script setup lang="ts">
import type { ResponsiveCount, Widget } from '@halogenhq/core';
import WidgetFolding from './widget-folding.vue';
import WidgetGrid from './widget-grid.vue';

defineProps<{
    widgets: Widget[];
    columns?: ResponsiveCount;
    // A list's header widgets are lower and fold behind a button, so that its records start on the first screen.
    aboveList?: boolean;
}>();
</script>

<template>
    <template v-if="widgets.length > 0">
        <WidgetFolding v-if="aboveList" :widgets="widgets">
            <WidgetGrid :widgets="widgets" :columns="columns" chart-size="compact" />
        </WidgetFolding>
        <WidgetGrid v-else :widgets="widgets" :columns="columns" chart-size="regular" />
    </template>
</template>
