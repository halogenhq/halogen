<script setup lang="ts">
import { cellState, type ResourceRecord } from '@halogenhq/core';
import { computed } from 'vue';
import type { EditableColumn } from '@/components/columns/editable-cell.vue';
import { isBlank } from '@/components/columns/placeholder';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

const PENDING_CONTROLS = {
    ToggleColumn: 'h-4.5 w-8 rounded-full',
    CheckboxColumn: 'size-4',
    TextInputColumn: 'h-7 w-32',
};

// Takes the width of the control that it stands for, by which the table decides how much room its titles get.
// A choice shows its label, with the room of its swatch before it and of the control's arrow at its end.
const { column, value, record, editable } = defineProps<{
    column: EditableColumn;
    value: unknown;
    record: ResourceRecord;
    editable: boolean;
}>();

const own = computed(() => cellState(record, column.name));
const label = computed(() => {
    if (column.component !== 'SelectColumn') return undefined;
    const chosen = column.relationship
        ? own.value?.label
        : column.options?.find((option) => option.value === String(value))?.label;
    return chosen ?? (isBlank(value) ? (column.placeholder ?? '—') : String(value));
});
</script>

<template>
    <Skeleton v-if="column.component !== 'SelectColumn'" :class="PENDING_CONTROLS[column.component]" />
    <span v-else :class="cn('block truncate', own?.color && 'ps-3.5', editable && 'pe-9')">{{ label }}</span>
</template>
