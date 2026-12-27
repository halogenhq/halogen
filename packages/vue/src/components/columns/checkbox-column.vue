<script setup lang="ts">
import type { CheckboxColumn, ResourceRecord } from '@halogenhq/core';
import type { CellWrite } from '@halogenhq/core/table';
import { CellControl, useCellWrite } from '@/components/columns/cell-write';
import { Checkbox } from '@/components/ui/checkbox';

const { column, value, write } = defineProps<{
    column: CheckboxColumn;
    value: unknown;
    record: ResourceRecord;
    write?: CellWrite | null;
}>();

const { error, save, disabled } = useCellWrite(() => write);
</script>

<template>
    <CellControl :error="error">
        <Checkbox
            :checked="value === true"
            :disabled="disabled"
            :aria-label="column.label"
            :aria-invalid="!!error"
            class="transition-none"
            @checked-change="(checked) => save(checked === true)"
        />
    </CellControl>
</template>
