<script setup lang="ts">
import type { ResourceRecord, SelectColumn } from '@halogenhq/core';
import type { CellWrite } from '@/components/columns/cell-write';
import OptionsCell from './options-cell.vue';
import RelationshipCell from './relationship-cell.vue';

const { column, value, record, write, optionsUrl } = defineProps<{
    column: SelectColumn;
    value: unknown;
    record: ResourceRecord;
    write?: CellWrite | null;
    optionsUrl?: string;
}>();
</script>

<template>
    <RelationshipCell
        v-if="column.relationship"
        :column="column"
        :value="value"
        :record="record"
        :write="write"
        :options-url="optionsUrl"
    />
    <OptionsCell v-else :column="column" :value="value" :record="record" :write="write" />
</template>
