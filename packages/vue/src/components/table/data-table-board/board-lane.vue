<script setup lang="ts">
import { colorClass, type Resource, type TableQuery } from '@halogenhq/core';
import type { BoardLane } from '@halogenhq/core/board';
import { cappedCount, type ListParams } from '@halogenhq/core/table';
import { computed, useId } from 'vue';
import Icon from '@/components/icon.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import MoreCards from './more-cards.vue';
import { Column } from './parts';

const { lane, shown, resource, query } = defineProps<{
    lane: BoardLane;
    // How many of the column's records the page holds.
    shown: number;
    // Whether a card can be selected.
    selects: boolean;
    resource: Resource;
    query: TableQuery;
    loading: boolean;
}>();
const emit = defineEmits<{ visit: [changes: ListParams] }>();
const t = useTranslator();
const heading = useId();
const label = computed(() => lane.label ?? t('table.board.blank'));
const capped = computed(() => cappedCount(lane.total, resource.table.countLimit));
const size = computed(() => query.perPage ?? resource.table.defaultPaginationPageOption);
// A column that holds fewer than it was asked for has reached the most that a page shows.
const hasMore = computed(
    () =>
        !resource.table.withoutPagination &&
        (query.limits?.[lane.key] ?? size.value) <= shown &&
        (shown < lane.total || capped.value !== null),
);
</script>

<template>
    <section
        :aria-labelledby="heading"
        class="flex w-72 shrink-0 snap-start flex-col rounded-xl bg-card-muted outline-ring/50 transition-colors duration-100 has-data-over:bg-accent has-data-over:outline-1 sm:max-w-88 sm:min-w-64 sm:flex-1 contrast-more:outline-1"
    >
        <component
            :is="resource.table.heading ? 'h3' : 'h2'"
            class="flex items-center gap-2 px-3 pt-2.5 pb-1.5 text-sm font-medium"
        >
            <Icon
                v-if="lane.icon"
                :name="lane.icon"
                aria-hidden="true"
                :class="cn('size-4 shrink-0', colorClass(lane.color ?? 'gray', 'text'))"
            />
            <span
                v-else-if="lane.color"
                aria-hidden="true"
                :class="cn('size-2 shrink-0 rounded-full', colorClass(lane.color, 'solid'))"
            />
            <span :id="heading" class="min-w-0 truncate">{{ label }}</span>
            <span class="ms-auto font-normal text-muted-foreground tabular-nums">{{
                capped === null ? lane.total : t('table.tabs.capped_count', { count: capped })
            }}</span>
        </component>
        <div class="flex max-h-[70svh] flex-1 flex-col gap-2 overflow-y-auto px-2 pt-1 pb-2">
            <Column
                :value="lane.key"
                :label="label"
                :unloaded="Math.max(0, lane.total - shown)"
                :aria-labelledby="heading"
                :aria-rowcount="capped === null ? lane.total : -1"
                :aria-multiselectable="selects || undefined"
                class="flex min-h-16 flex-[1_0_auto] flex-col gap-2"
            >
                <slot />
            </Column>
            <MoreCards
                v-if="hasMore"
                :key="shown"
                :label="t('table.board.more_in', { column: label })"
                :loading="loading"
                @more="emit('visit', { [`limits[${lane.key}]`]: shown + size })"
            />
        </div>
    </section>
</template>
