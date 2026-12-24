<script setup lang="ts">
import { CELL } from '@/components/table/data-table-cells';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import GroupTitle from './group-title.vue';

defineProps<{ columns: number; title: string; collapsible: boolean; collapsed: boolean }>();
defineEmits<{ toggle: [] }>();
// At the heading's end, for a group that is collapsed or sums up a single column.
defineSlots<{ summary?: () => unknown }>();
</script>

<template>
    <TableRow data-group-row="" class="bg-muted hover:bg-muted">
        <TableCell :colspan="columns" :class="cn(CELL, 'py-1')">
            <!-- As wide as the table's box at most, where a table that scrolls is wider. -->
            <div
                class="sticky start-(--select-padding,var(--cell-padding)) flex w-fit max-w-[calc(100cqw-(--spacing(8)))] flex-wrap items-center gap-x-3 gap-y-0.5 whitespace-normal"
            >
                <GroupTitle
                    :title="title"
                    :collapsible="collapsible"
                    :collapsed="collapsed"
                    @toggle="$emit('toggle')"
                />
                <slot name="summary" />
            </div>
        </TableCell>
    </TableRow>
</template>
