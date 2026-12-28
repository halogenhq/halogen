<script setup lang="ts">
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
import type { RowState } from '@/components/table/data-table-cells';

defineProps<{ row: RowState }>();
</script>

<template>
    <MovesMenu :title="row.title"><SortableMoves :value="row.key" /></MovesMenu>
</template>
