<script setup lang="ts">
import { CELL } from '@/components/table/data-table-cells';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

defineProps<{ columns: number; title: string }>();
</script>

<template>
    <TableRow class="hover:bg-transparent">
        <TableCell :colspan="columns" :class="cn(CELL, 'h-10 bg-muted')">{{ title }}</TableCell>
    </TableRow>
</template>
