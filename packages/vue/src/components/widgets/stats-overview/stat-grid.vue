<script lang="ts">
// More characters than half a phone holds of a figure.
const LONG = 11;
</script>

<script setup lang="ts">
import type { Stat } from '@halogenhq/core';
import { gridItem, hasLine, statPlaces } from '@halogenhq/core/grid';
import { computed } from 'vue';
import StatCell from './stat-cell.vue';
import { useWritten } from './use-written';
import { GridLayout } from '@/components/fields/grid';
import type { WidgetReload } from '@/components/widgets/widget-reload';
import { cn } from '@/lib/cn';

const { stats, reload } = defineProps<{
    stats: Stat[];
    reload?: WidgetReload;
    isHeaded: boolean;
}>();

const written = useWritten();
const figures = computed(() => stats.map((stat) => written(stat, stat.value) ?? stat.value));
const places = computed(() =>
    statPlaces(
        stats.map((stat, index) => ({
            isWide: (!!reload && !!stat.ranges && !!stat.range) || hasLine(stat),
            hasLine: hasLine(stat),
            isLong: String(figures.value[index] ?? '').length > LONG,
        })),
    ),
);
const spans = computed(() => {
    const { columns, spans } = places.value;
    return stats.map((_, index) => gridItem(columns, { columnSpan: spans[index] }, 1));
});
</script>

<template>
    <!-- Each figure draws the rules before and over it, which the card cuts at its own edges. -->
    <GridLayout :columns="places.columns" :class="cn('-ms-px gap-0', !isHeaded && '-mt-px')">
        <div
            v-for="(stat, index) in stats"
            :key="index"
            :class="cn('min-w-0 border-s border-t', spans[index].className)"
            :style="spans[index].style"
        >
            <StatCell :stat="stat" :figure="figures[index]" :is-line-under="places.isLineUnder" :reload="reload" />
        </div>
    </GridLayout>
</template>
