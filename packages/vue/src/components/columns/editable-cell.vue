<script lang="ts">
import type { BuiltinColumn } from '@halogenhq/core';

export type EditableColumn = Extract<
    BuiltinColumn,
    { component: 'ToggleColumn' | 'CheckboxColumn' | 'SelectColumn' | 'TextInputColumn' }
>;
</script>

<script setup lang="ts">
import type { ResourceRecord } from '@halogenhq/core';
import { computed } from 'vue';
import { cellWrite, type CellEdit } from '@/components/columns/cell-write';
import CheckboxColumnCell from '@/components/columns/checkbox-column.vue';
import { SelectColumnCell } from '@/components/columns/select-column';
import TextInputColumnCell from '@/components/columns/text-input-column.vue';
import ToggleColumnCell from '@/components/columns/toggle-column.vue';

// A chunk of its own, so that a list whose cells only show their values loads none of the controls.
const { column, value, record, edit } = defineProps<{
    column: EditableColumn;
    value: unknown;
    record: ResourceRecord;
    edit?: CellEdit | null;
}>();

const write = computed(() => (edit ? cellWrite(edit, column) : null));
</script>

<template>
    <ToggleColumnCell
        v-if="column.component === 'ToggleColumn'"
        :column="column"
        :value="value"
        :record="record"
        :write="write"
    />
    <CheckboxColumnCell
        v-else-if="column.component === 'CheckboxColumn'"
        :column="column"
        :value="value"
        :record="record"
        :write="write"
    />
    <SelectColumnCell
        v-else-if="column.component === 'SelectColumn'"
        :column="column"
        :value="value"
        :record="record"
        :write="write"
        :options-url="edit?.optionsUrl"
    />
    <TextInputColumnCell v-else :column="column" :value="value" :record="record" :write="write" />
</template>
