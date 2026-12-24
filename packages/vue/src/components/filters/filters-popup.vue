<script setup lang="ts">
import { computed } from 'vue';
import FiltersDialog from '@/components/filters/filters-dialog.vue';
import FiltersDropdown from '@/components/filters/filters-dropdown.vue';
import type { FiltersProps } from '@/components/filters/table-filters';

const props = defineProps<FiltersProps & { sheet: boolean }>();

const given = computed<FiltersProps>(() => {
    const { sheet: _, ...rest } = props;
    return rest;
});
</script>

<template>
    <FiltersDialog v-if="sheet || layout === 'modal'" v-bind="given" />
    <FiltersDropdown v-else v-bind="given" />
</template>
