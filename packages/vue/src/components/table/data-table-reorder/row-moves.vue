<script setup lang="ts">
import type { RowState } from '@halogenhq/core/table';
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';

defineProps<{ row: RowState }>();
</script>

<template>
    <MovesMenu :title="row.title"><SortableMoves :value="row.key" /></MovesMenu>
</template>
