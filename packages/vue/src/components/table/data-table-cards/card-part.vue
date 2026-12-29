<script setup lang="ts">
import type { Alignment, Column, ColumnLayout, ResourceRecord } from '@halogenhq/core';
import { SPLIT_FROM } from '@halogenhq/core/table';
import { computed } from 'vue';
import { cn } from '@/lib/cn';
import CardCell from './card-cell.vue';
import CardPanel from './card-panel.vue';

const STACK_ALIGNMENTS: Record<Alignment, string> = {
    start: 'items-start text-start',
    center: 'items-center text-center',
    end: 'items-end text-end',
};

defineOptions({ name: 'CardPart' });
const { part, columns } = defineProps<{ part: ColumnLayout; columns: Map<string, Column>; record: ResourceRecord }>();
const column = computed(() => (part.type === 'column' ? columns.get(part.name) : undefined));
const layout = computed(() => {
    if (part.type === 'split') return cn('flex gap-3', part.from ? SPLIT_FROM[part.from] : 'flex-row items-center');
    if (part.type === 'stack') return cn('flex flex-col gap-1', STACK_ALIGNMENTS[part.alignment ?? 'start']);
    return undefined;
});
// In a split, a column that grows, a stack or a panel takes the room that the other parts leave.
const share = (inner: ColumnLayout) =>
    part.type !== 'split'
        ? undefined
        : inner.type !== 'column' || columns.get(inner.name)?.grow
          ? 'flex-1'
          : 'shrink-0';
</script>

<template>
    <div v-if="column" :data-column="column.name" class="min-w-0">
        <span class="sr-only">{{ `${column.label}: ` }}</span>
        <CardCell :column="column" :record="record" />
    </div>
    <component
        :is="part.type === 'panel' ? CardPanel : 'div'"
        v-else-if="part.type !== 'column'"
        v-bind="
            part.type === 'panel'
                ? { collapsible: part.collapsible === true, collapsed: part.collapsed === true }
                : { class: layout }
        "
    >
        <div v-for="(inner, index) in part.components" :key="index" :class="cn('min-w-0', share(inner))">
            <CardPart :part="inner" :columns="columns" :record="record" />
        </div>
    </component>
</template>
