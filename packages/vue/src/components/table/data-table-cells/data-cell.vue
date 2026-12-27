<script setup lang="ts">
import type { Column } from '@halogenhq/core';
import { computed } from 'vue';
import { useRow, useRows } from './context';
import LinkedCell from './linked-cell.vue';
import TreeCell from './tree-cell.vue';

const { column, ...cell } = defineProps<{
    column: Column;
    value: unknown;
    truncate?: boolean;
    card?: boolean;
    withoutDescription?: boolean;
}>();
const rows = useRows();
const row = useRow();
const place = computed(() => (rows.tree?.column === column.name ? row().tree : null));
</script>

<template>
    <TreeCell
        v-if="rows.tree && place"
        :place="place"
        :title="row().title"
        :focusable="rows.tree.focusable"
        @toggle="(open) => rows.tree?.toggle(row().key, open)"
    >
        <LinkedCell :column="column" v-bind="cell" />
    </TreeCell>
    <LinkedCell v-else :column="column" v-bind="cell" />
</template>
