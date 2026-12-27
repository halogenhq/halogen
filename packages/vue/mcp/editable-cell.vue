<script setup lang="ts">
import type { ResourceRecord } from '@halogenhq/core';
import CheckboxColumnCell from '@/components/columns/checkbox-column.vue';
import type { EditableColumn } from '@/components/columns/editable-cell.vue';
import TextInputColumnCell from '@/components/columns/text-input-column.vue';
import ToggleColumnCell from '@/components/columns/toggle-column.vue';
import Choice from './choice.vue';

// Takes the place of the panel's in the card, which saves no cell, so that no list of choices comes with it.
const { column, value, record } = defineProps<{
    column: EditableColumn;
    value: unknown;
    record: ResourceRecord;
}>();
defineOptions({ inheritAttrs: false });
</script>

<template>
    <ToggleColumnCell
        v-if="column.component === 'ToggleColumn'"
        :column="column"
        :value="value"
        :record="record"
        :write="null"
    />
    <CheckboxColumnCell
        v-else-if="column.component === 'CheckboxColumn'"
        :column="column"
        :value="value"
        :record="record"
        :write="null"
    />
    <Choice v-else-if="column.component === 'SelectColumn'" :column="column" :value="value" :record="record" />
    <TextInputColumnCell v-else :column="column" :value="value" :record="record" :write="null" />
</template>
