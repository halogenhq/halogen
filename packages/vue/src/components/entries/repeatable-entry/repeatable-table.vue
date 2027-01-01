<script lang="ts">
import type { Alignment } from '@halogenhq/core';

const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };
</script>

<script setup lang="ts">
import type { Component, EntryStates, RepeatableEntry } from '@halogenhq/core';
import { gridColumns } from '@halogenhq/core/grid';
import type { EntrySchema } from './schema';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

const { component, items } = defineProps<{ component: RepeatableEntry; items: EntryStates[] }>();
defineSlots<{ schema: (scope: EntrySchema) => unknown }>();

type Column = NonNullable<RepeatableEntry['table']>[number];

// The column's header names the cell, so the entry's own label is only read out, and its value lies in a flex box that
// the column's alignment reaches through the entry's.
const cellOf = (column: Column, index: number) => {
    const child = component.children[index];
    return {
        ...child,
        hiddenLabel: true,
        alignment: ('alignment' in child ? child.alignment : undefined) ?? column.alignment,
    } as Component;
};
</script>

<template>
    <div :class="cn('min-w-0 overflow-x-auto', component.contained !== false && 'rounded-lg border')">
        <Table>
            <TableHeader>
                <TableRow>
                    <TableHead
                        v-for="(column, index) in component.table"
                        :key="index"
                        :class="
                            cn(
                                column.alignment && ALIGNMENTS[column.alignment],
                                column.wrapHeader && 'whitespace-normal',
                            )
                        "
                        :style="column.width ? { width: column.width } : undefined"
                    >
                        <span :class="cn(column.hiddenHeaderLabel && 'sr-only')">{{ column.label }}</span>
                    </TableHead>
                </TableRow>
            </TableHeader>
            <TableBody>
                <TableRow v-for="(item, row) in items" :key="row">
                    <TableCell
                        v-for="(column, index) in component.table"
                        :key="index"
                        :class="cn('whitespace-normal', column.alignment && ALIGNMENTS[column.alignment])"
                    >
                        <slot
                            v-if="component.children[index]"
                            name="schema"
                            :components="[cellOf(column, index)]"
                            :columns="gridColumns({})"
                            :states="item"
                            :index="row"
                            :fits="true"
                        />
                    </TableCell>
                </TableRow>
            </TableBody>
        </Table>
    </div>
</template>
