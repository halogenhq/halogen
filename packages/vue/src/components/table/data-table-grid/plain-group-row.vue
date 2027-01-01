<script setup lang="ts">
import { CELL } from '@halogenhq/core/table';
import { TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

// As high as the group's row that comes, whose button that folds it is the higher.
defineProps<{ columns: number; title: string; collapsible: boolean }>();
</script>

<template>
    <TableRow class="hover:bg-transparent">
        <TableCell :colspan="columns" :class="cn(CELL, 'bg-muted py-1')">
            <div :class="cn('flex items-center font-medium', collapsible && 'min-h-7')">{{ title }}</div>
        </TableCell>
    </TableRow>
</template>
