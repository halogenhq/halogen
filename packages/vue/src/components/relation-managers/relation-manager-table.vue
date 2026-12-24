<script setup lang="ts">
import { managerProp, type RelationManagerTable, type Resource, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import ManagerTable from './manager-table.vue';

// The table's state lives under the relation's name in the page's query string, and each write reloads the manager's
// table alone. The heading and the header's actions open the table's card. Without a heading, the actions sit in its
// toolbar beside the search, or above it on a narrow list.
const { name, owner, record, readOnly } = defineProps<{
    // Names the manager's URLs and its table's query string keys.
    name: string;
    owner: Resource;
    record: ResourceRecord;
    readOnly: boolean;
}>();
defineSlots<{
    // A section's heading, which shares the row of the header's actions.
    heading?: () => unknown;
}>();

const page = usePage();
const table = computed(() => page.props[managerProp(name)] as RelationManagerTable | undefined);
</script>

<template>
    <ManagerTable v-if="table" :name="name" :owner="owner" :record="record" :read-only="readOnly" :table="table">
        <template v-if="$slots.heading" #heading><slot name="heading" /></template>
    </ManagerTable>
</template>
