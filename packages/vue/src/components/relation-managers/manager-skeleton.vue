<script setup lang="ts">
import { Card } from '@/components/ui/card';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// A relation's table while its records, or the managers' own code, are on their way.
const { label } = defineProps<{ label: string }>();
defineSlots<{ heading?: () => unknown }>();

// They stand in for a table while it loads.
const SKELETON_ROWS = 3;

const t = useTranslator();
</script>

<template>
    <Card class="gap-0 divide-y py-0" aria-busy="true">
        <span class="sr-only">{{ t('table.loading', { label }) }}</span>
        <div v-if="$slots.heading" class="px-4 py-3"><slot name="heading" /></div>
        <div v-for="row in SKELETON_ROWS" :key="row" aria-hidden="true" class="flex h-10 items-center px-4">
            <Skeleton class="h-4 w-full" />
        </div>
    </Card>
</template>
