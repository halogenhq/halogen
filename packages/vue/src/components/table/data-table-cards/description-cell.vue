<script setup lang="ts">
import type { Column, ResourceRecord } from '@halogenhq/core';
import CardCell from './card-cell.vue';
import { isDate } from './places';

defineProps<{ column: Column; record: ResourceRecord }>();
</script>

<template>
    <span :data-column="column.name" class="flex min-w-0">
        <span class="sr-only">{{ `${column.label}: ` }}</span>
        <CardCell :column="column" :record="record" :truncate="!isDate(column)" />
    </span>
</template>
