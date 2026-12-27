<script setup lang="ts">
import { cellState, type ResourceRecord, type SelectColumn } from '@halogenhq/core';
import { computed } from 'vue';
import { useChoice } from '@/components/columns/select-column/choice';
import ReadOnlyChoice from '@/components/columns/select-column/read-only-choice.vue';

const { column, value, record } = defineProps<{
    column: SelectColumn;
    value: unknown;
    record: ResourceRecord;
}>();

const { chosen, placeholder, swatch } = useChoice(() => ({ column, value, record }));
const label = computed(
    () =>
        cellState(record, column.name)?.label ??
        column.options?.find((option) => option.value === chosen.value)?.label ??
        (chosen.value || placeholder.value),
);
</script>

<template>
    <ReadOnlyChoice :label="label" :swatch="swatch" />
</template>
