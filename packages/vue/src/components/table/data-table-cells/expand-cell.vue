<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const ExpandToggle = lazyPart(() => import('@/components/table/data-table-expansion/expand-toggle.vue'));
</script>

<script setup lang="ts">
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useRow, useRows } from './context';

// `inline` on a card's first line, which its triggers keep to.
defineProps<{ inline?: boolean }>();
const rows = useRows();
const row = useRow();
</script>

<template>
    <PartSuspense v-if="row().expands">
        <ExpandToggle
            :expanded="row().expanded"
            :controls="rows.expansionId(row().key)"
            :title="row().title"
            :inline="inline"
            @toggle="rows.toggleExpanded(row().key)"
        />
        <template #fallback><Skeleton :class="inline ? 'size-6' : 'size-7'" /></template>
    </PartSuspense>
</template>
