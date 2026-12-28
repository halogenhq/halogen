<script setup lang="ts">
import { ListTable } from '@/components/table/data-table';
import type { DataTableSlots, ListProps } from '@/components/table/data-table-props';
import { clientTable } from '@/lib/client-table-features';

const props = defineProps<ListProps>();
defineSlots<DataTableSlots>();
</script>

<template>
    <ListTable v-bind="props" :client="clientTable">
        <template v-if="$slots.actions" #actions><slot name="actions" /></template>
        <template v-if="$slots.header" #header><slot name="header" /></template>
        <template v-if="$slots.headingEnd" #headingEnd><slot name="headingEnd" /></template>
        <template v-if="$slots.expansion" #expansion="scope"><slot name="expansion" v-bind="scope" /></template>
    </ListTable>
</template>
