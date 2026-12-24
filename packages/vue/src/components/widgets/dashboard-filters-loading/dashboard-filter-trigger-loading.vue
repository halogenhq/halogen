<script setup lang="ts">
import type { FormValues } from '@halogenhq/core';
import { applied } from './filters-row';
import { FilterButton } from '@/components/patterns/filter-button';

defineProps<{ values: FormValues }>();
</script>

<template>
    <div class="flex min-w-0 flex-col gap-2">
        <FilterButton :count="Object.keys(applied(values)).length" disabled class="self-start" />
    </div>
</template>
