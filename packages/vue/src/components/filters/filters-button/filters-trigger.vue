<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The dropdown, the modal or the phone's sheet behind the button loads with the first list that has one.
const FiltersPopup = lazyPart(() => import('@/components/filters/filters-popup.vue'));
</script>

<script setup lang="ts">
import type { FiltersProps } from '@/components/filters/table-filters';
import { FilterButton } from '@/components/patterns/filter-button';
import PartSuspense from '@/components/suspense.vue';

const props = defineProps<FiltersProps & { sheet: boolean }>();
</script>

<template>
    <PartSuspense>
        <FiltersPopup v-bind="props" />
        <template #fallback><FilterButton :count="Object.keys(values).length" disabled /></template>
    </PartSuspense>
</template>
