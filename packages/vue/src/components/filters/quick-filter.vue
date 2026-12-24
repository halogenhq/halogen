<script setup lang="ts">
import { sameJson, type Filter, type FilterForm, type FilterValue } from '@halogenhq/core';
import { isListed } from '@halogenhq/core/filters';
import { computed, shallowRef, watch } from 'vue';
import FilterPopover from '@/components/filters/filter-popover.vue';
import type { FilterSlots } from '@/components/filters/filter-select';
import SelectFilter from '@/components/filters/select-filter.vue';
import TernaryFilter from '@/components/filters/ternary-filter.vue';

// One filter behind a button of its own, which applies as it changes: a list of choices opens by itself, and any other
// control in a popover, or in a bottom sheet on a phone. The `trigger` slot draws the button, which `label` names.
const { filter, value, labels, form, optionsUrl, label, defaultOpen } = defineProps<{
    filter: Filter;
    value: FilterValue | undefined;
    labels: Record<string, string>;
    form?: FilterForm;
    optionsUrl: string;
    label: string;
    defaultOpen?: boolean;
}>();
const emit = defineEmits<{
    change: [value: FilterValue | undefined];
    openChange: [open: boolean];
    openChangeComplete: [open: boolean];
}>();
defineSlots<FilterSlots>();

// What the list was last asked for, which its answer brings back.
const draft = shallowRef(value);
watch(
    () => value,
    (next, seen) => {
        if (!sameJson(next, seen)) draft.value = next;
    },
);
function change(next: FilterValue | undefined) {
    draft.value = next;
    emit('change', next);
}

const listed = computed(() => (isListed(filter) ? filter : null));
const control = computed(() => ({
    value: draft.value,
    labels,
    optionsUrl,
    popup: {
        label,
        defaultOpen,
        onOpenChange: (open: boolean) => emit('openChange', open),
        onOpenChangeComplete: (open: boolean) => emit('openChangeComplete', open),
    },
}));
</script>

<template>
    <SelectFilter v-if="listed?.component === 'SelectFilter'" v-bind="control" :filter="listed" @change="change">
        <template #trigger="scope"><slot name="trigger" v-bind="scope" /></template>
    </SelectFilter>
    <TernaryFilter v-else-if="listed" v-bind="control" :filter="listed" @change="change">
        <template #trigger="scope"><slot name="trigger" v-bind="scope" /></template>
    </TernaryFilter>
    <FilterPopover
        v-else
        :filter="filter"
        :value="value"
        :labels="labels"
        :form="form"
        :options-url="optionsUrl"
        :label="label"
        :default-open="defaultOpen"
        @change="(next) => $emit('change', next)"
        @open-change="(open) => $emit('openChange', open)"
        @open-change-complete="(open) => $emit('openChangeComplete', open)"
    >
        <template #trigger="scope"><slot name="trigger" v-bind="scope" /></template>
    </FilterPopover>
</template>
