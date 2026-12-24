<script setup lang="ts">
import type { Column, ResourceRecord } from '@halogenhq/core';
import { DataCell } from '@/components/table/data-table-cells';

defineProps<{ column: Column; record: ResourceRecord; truncate?: boolean; withoutDescription?: boolean }>();
</script>

<template>
    <DataCell
        :column="column"
        :value="record[column.name]"
        card
        :truncate="truncate"
        :without-description="withoutDescription"
    />
</template>
