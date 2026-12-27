<script setup lang="ts">
import { trim, type Chart } from '@halogenhq/core';
import { ChevronDownIcon } from '@lucide/vue';
import { computed } from 'vue';
import { Button } from '@/components/patterns/button';
import WidgetSelect from '@/components/widgets/widget-select.vue';
import { useTranslator } from '@/lib/i18n';

// The chart's filter and its toggle, at the end of its title's line.
const { data, heading } = defineProps<{
    data: Chart;
    // The query string carries the chart's filter under it, as `growth[filter]=yearly`.
    name: string;
    // Picking another filter reloads it alone.
    prop: string;
    heading?: string | null;
}>();
const open = defineModel<boolean>('open', { required: true });

const t = useTranslator();
const filters = computed(() => data.filter?.options.map(({ value, label }) => ({ value, label })) ?? []);
</script>

<template>
    <WidgetSelect
        v-if="data.filter"
        :label="trim(t('widgets.chart.filter', { heading: heading ?? '' }))"
        :reload="{ name, prop }"
        query-key="filter"
        :value="data.filter.value"
        :items="filters"
    />
    <Button
        v-if="data.collapsible"
        variant="ghost"
        size="icon-sm"
        class="-me-1.5"
        :aria-expanded="open"
        :aria-label="trim(t(open ? 'widgets.chart.collapse' : 'widgets.chart.expand', { heading: heading ?? '' }))"
        @click="open = !open"
    >
        <ChevronDownIcon aria-hidden="true" :class="open ? 'rotate-180' : undefined" />
    </Button>
</template>
