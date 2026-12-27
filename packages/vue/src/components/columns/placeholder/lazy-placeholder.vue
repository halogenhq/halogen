<script setup lang="ts">
import type { StyleValue } from 'vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// Holds the place of a lazy column's value, which arrives after the row once the table shows. `box` is the value's own
// size where the column knows it.
const { label, box } = defineProps<{ label: string; box?: StyleValue }>();

const t = useTranslator();
</script>

<template>
    <span class="inline-flex align-middle">
        <Skeleton aria-hidden="true" class="h-4 w-16" :style="box" />
        <span class="sr-only">{{ t('table.lazy_value', { label }) }}</span>
    </span>
</template>
