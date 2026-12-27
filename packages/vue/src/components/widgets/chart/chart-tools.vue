<script setup lang="ts">
import type { Chart } from '@halogenhq/core';
import { isChartEmpty } from '@halogenhq/core/chart';
import { computed } from 'vue';
import ChartKey from './chart-key.vue';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';

// What a chart's card shows beside its title: its legend, which leaves the drawing its height, then the toggle of its
// values and the controls of a chart that has some.
const {
    data,
    shown = true,
    colorsGroups = false,
} = defineProps<{
    data: Chart;
    heading?: string | null;
    shown?: boolean;
    colorsGroups?: boolean;
}>();
const withData = defineModel<boolean>('withData', { required: true });
defineSlots<{ controls?: () => unknown }>();

const t = useTranslator();
const draws = computed(() => shown && !isChartEmpty(data));
</script>

<template>
    <div v-if="draws" class="order-last basis-full empty:hidden @lg:order-none @lg:min-w-48 @lg:flex-1">
        <ChartKey :data="data" :heading="heading" :colors-groups="colorsGroups" />
    </div>
    <div class="ms-auto flex shrink-0 items-center gap-1 empty:hidden">
        <Button
            v-if="draws"
            variant="ghost"
            size="sm"
            class="last:-me-2.75"
            :aria-expanded="withData"
            @click="withData = !withData"
        >
            {{ t(withData ? 'widgets.chart.hide_data' : 'widgets.chart.data') }}
        </Button>
        <slot name="controls" />
    </div>
</template>
