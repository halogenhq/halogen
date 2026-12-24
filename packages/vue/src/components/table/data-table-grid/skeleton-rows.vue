<script setup lang="ts">
import { CELL } from '@/components/table/data-table-cells';
import { Skeleton } from '@/components/ui/skeleton';
import { TableCell, TableRow } from '@/components/ui/table';
import { SKELETON_ROWS } from './skeleton';

defineProps<{ columns: number; label: string }>();
</script>

<template>
    <TableRow
        v-for="row in SKELETON_ROWS"
        :key="row"
        :aria-hidden="row > 1 ? true : undefined"
        class="h-10 group-data-[halogen-density=comfortable]/table:h-12 hover:bg-transparent"
    >
        <TableCell v-for="column in columns" :key="column" :class="CELL">
            <Skeleton class="h-4 w-full max-w-48" />
            <span v-if="row === 1 && column === 1" class="sr-only">{{ label }}</span>
        </TableCell>
    </TableRow>
</template>
