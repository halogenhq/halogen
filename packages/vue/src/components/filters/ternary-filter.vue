<script setup lang="ts">
import { ternaryOptions, type FilterOf } from '@halogenhq/core/filters';
import { computed } from 'vue';
import { FilterSelect, type FilterEmits, type FilterProps, type FilterSlots } from '@/components/filters/filter-select';
import { useTranslator } from '@/lib/i18n';

// `filter[name]` is `1` or `0`, or absent.
const props = defineProps<FilterProps<FilterOf<'TernaryFilter' | 'TrashedFilter'>>>();
defineEmits<FilterEmits>();
defineSlots<FilterSlots>();

const t = useTranslator();
const options = computed(() => ternaryOptions(props.filter, t));
</script>

<template>
    <FilterSelect
        :filter="filter"
        :value="value"
        :labels="labels"
        :label-id="labelId"
        :popup="popup"
        :options="options"
        @change="(next) => $emit('change', next)"
    >
        <template v-if="$slots.trigger" #trigger="scope"><slot name="trigger" v-bind="scope" /></template>
    </FilterSelect>
</template>
