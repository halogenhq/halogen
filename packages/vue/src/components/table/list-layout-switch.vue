<script setup lang="ts">
import type { ListLayout, Table } from '@halogenhq/core';
import { CalendarDaysIcon, ChartNoAxesGanttIcon, KanbanIcon, Rows3Icon } from '@lucide/vue';
import { computed, useId } from 'vue';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { NameTip } from '@/components/patterns/tip';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

const ROWS = 'rows';

const { table, compact = false } = defineProps<{
    table: Pick<Table, 'board' | 'calendar' | 'planner'>;
    // None for the rows.
    layout?: ListLayout;
    // A toolbar's switch shows the icons alone, whose tooltips name them.
    compact?: boolean;
}>();
const emit = defineEmits<{ layout: [layout: ListLayout | undefined] }>();
const t = useTranslator();
const label = useId();
const choices = computed(() =>
    [
        { value: ROWS, label: t('table.list_layout.rows'), icon: Rows3Icon, isOffered: true },
        { value: 'board', label: t('table.list_layout.board'), icon: KanbanIcon, isOffered: !!table.board },
        {
            value: 'calendar',
            label: t('table.list_layout.calendar'),
            icon: CalendarDaysIcon,
            isOffered: !!table.calendar,
        },
        {
            value: 'planner',
            label: t('table.list_layout.planner'),
            icon: ChartNoAxesGanttIcon,
            isOffered: !!table.planner,
        },
    ].filter((choice) => choice.isOffered),
);
</script>

<template>
    <div class="flex flex-col gap-2">
        <span :id="label" :class="cn('text-sm font-medium', compact && 'sr-only')">{{
            t('table.list_layout.label')
        }}</span>
        <Segmented
            :aria-labelledby="label"
            :class="cn(!compact && 'w-full')"
            :value="layout ?? ROWS"
            @update:value="(next: string) => emit('layout', next === ROWS ? undefined : (next as ListLayout))"
        >
            <template v-for="choice in choices" :key="choice.value">
                <NameTip v-if="compact" :name="choice.label">
                    <template #render="{ props, children }">
                        <Segment :value="choice.value" v-bind="props" class="w-8">
                            <component :is="children" />
                        </Segment>
                    </template>
                    <component :is="choice.icon" aria-hidden="true" />
                </NameTip>
                <Segment v-else :value="choice.value" class="flex-1">
                    <component :is="choice.icon" aria-hidden="true" />
                    {{ choice.label }}
                </Segment>
            </template>
        </Segmented>
    </div>
</template>
