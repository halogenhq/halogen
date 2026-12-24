<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { cellUrl, isEditableColumn, isWithoutClick, recordLinkColumn } from '@halogenhq/core/table';
import { computed } from 'vue';
import { ColumnCell } from '@/components/columns/column-cell';
import { Bare } from '@/lib/bare';
import CellUrl from './cell-url.vue';
import { useRow, useRows } from './context';
import RowLink from './row-link.vue';

// The row takes the focus, and Enter on it follows the link that the row's link column holds, as a click does.
const { column, value, truncate, withoutDescription } = defineProps<{
    column: Column;
    value: unknown;
    truncate?: boolean;
    withoutDescription?: boolean;
}>();
const rows = useRows();
const row = useRow();
const url = computed(() => (rows.withoutLinks ? undefined : cellUrl(row().record, column.name)));
const action = computed(() =>
    !url.value && 'action' in column && typeof column.action === 'string'
        ? rows.columnAction(row(), column.action)
        : null,
);
const target = computed(() => (column.name === recordLinkColumn(rows.linkColumns, row().record) ? row().target : null));
const editable = computed(() => isEditableColumn(column));
const hasOwnClick = computed(() => isWithoutClick(column) || editable.value || !!url.value);
const cell = computed(() => ({
    column,
    value,
    record: row().record,
    edit: editable.value ? rows.edit(row(), column.name) : undefined,
    truncate,
    withoutDescription,
}));
</script>

<template>
    <component
        :is="hasOwnClick ? 'div' : Bare"
        v-bind="hasOwnClick ? { 'data-without-click': '', class: 'max-w-full min-w-0' } : {}"
    >
        <ColumnCell v-bind="cell">
            <template v-if="url" #link="{ content }">
                <CellUrl :url="url" :new-tab="'openUrlInNewTab' in column && column.openUrlInNewTab === true">
                    <component :is="content" />
                </CellUrl>
            </template>
            <template v-else-if="action" #link="{ content }">
                <button
                    type="button"
                    class="cursor-pointer rounded-sm text-start hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
                    @click="action.run($event.currentTarget as HTMLElement)"
                >
                    <component :is="content" /><span class="sr-only">: {{ action.label }}</span>
                </button>
            </template>
            <template v-else-if="target" #link="{ content }">
                <RowLink :target="target" :panel-path="rows.panelPath" :focusable="rows.focusableLinks">
                    <component :is="content" />
                </RowLink>
            </template>
        </ColumnCell>
    </component>
</template>
