<script setup lang="ts">
import { SortableMove } from '@/components/fields/sortable';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
import { useTranslator } from '@/lib/i18n';

// The two moves of a list's item.
defineProps<{ value: string }>();
const t = useTranslator();
</script>

<template>
    <SortableMove v-for="by in [-1, 1]" :key="by" :item="value" :by="by">
        <template #render="{ props, state }">
            <DropdownMenuItem v-bind="props" :disabled="state.disabled">
                {{ t(by < 0 ? 'table.reorder.move_up' : 'table.reorder.move_down') }}
            </DropdownMenuItem>
        </template>
    </SortableMove>
</template>
