<script setup lang="ts">
import type { ResourceRecord, ToggleColumn } from '@halogenhq/core';
import type { CellWrite } from '@halogenhq/core/table';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import { ToggleSwitch } from '@/components/fields/toggle';

const { column, value, write } = defineProps<{
    column: ToggleColumn;
    value: unknown;
    record: ResourceRecord;
    write?: CellWrite | null;
}>();

const { error, save, disabled } = useCellWrite(() => write);
</script>

<template>
    <CellControl :error="error">
        <ToggleSwitch
            :checked="value === true"
            :disabled="disabled"
            :on-icon="column.onIcon"
            :off-icon="column.offIcon"
            :on-color="column.onColor"
            :off-color="column.offColor"
            :aria-label="column.label"
            :aria-invalid="!!error"
            @update:checked="save"
        />
    </CellControl>
</template>
