<script setup lang="ts">
import type { Column, ResourceRecord } from '@halogenhq/core';
import { isDateColumn } from '@halogenhq/core/table';
import CardCell from './card-cell.vue';

defineProps<{ column: Column; record: ResourceRecord }>();
</script>

<template>
    <span :data-column="column.name" class="flex min-w-0">
        <span class="sr-only">{{ `${column.label}: ` }}</span>
        <CardCell :column="column" :record="record" :truncate="!isDateColumn(column)" />
    </span>
</template>
