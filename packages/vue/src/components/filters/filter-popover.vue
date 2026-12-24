<script setup lang="ts">
import type { Filter, FilterForm, FilterValue } from '@halogenhq/core';
import { onMounted, ref, useTemplateRef, watch } from 'vue';
import type { FilterSlots } from '@/components/filters/filter-select';
import { FiltersForm } from '@/components/filters/table-filters';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { cn } from '@/lib/cn';
import { useIsBelow } from '@/lib/use-breakpoint';

const {
    filter,
    value,
    labels,
    form: held,
    optionsUrl,
    label,
    defaultOpen = false,
} = defineProps<{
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

const sheet = useIsBelow('sm');
const open = ref(false);
// A popover that mounts open leaves the focus where it was, so one that a menu asks for opens after it mounts.
onMounted(() =>
    watch(
        () => defaultOpen,
        (opens) => (open.value = opens),
        { immediate: true },
    ),
);
const form = useTemplateRef<InstanceType<typeof FiltersForm>>('form');
function show(next: boolean) {
    open.value = next;
    emit('openChange', next);
}
// What the user wrote last may still wait for its delay, so closing submits it, which closes the popover.
const change = (next: boolean) => (next || !form.value ? show(next) : form.value.submit());
</script>

<template>
    <Popover
        :open="open"
        :presentation="sheet ? 'sheet' : 'popover'"
        @open-change="change"
        @open-change-complete="(opens: boolean) => $emit('openChangeComplete', opens)"
    >
        <PopoverTrigger :aria-label="label">
            <template #render="{ props }"><slot name="trigger" :props="props" /></template>
        </PopoverTrigger>
        <PopoverContent
            align="start"
            :aria-label="filter.label"
            :class="
                cn(
                    'responsive-dialog @container max-w-(--available-width) p-4',
                    filter.component === 'QueryBuilder' ? 'w-2xl' : 'w-sm',
                )
            "
        >
            <FiltersForm
                ref="form"
                :table="{ filters: [filter], filtersFormColumns: { default: 1 } }"
                :values="value === undefined ? {} : { [filter.name]: value }"
                :labels="{ [filter.name]: labels }"
                :forms="held && { [filter.name]: held }"
                :options-url="optionsUrl"
                :deferred="false"
                @apply="(values) => $emit('change', values[filter.name])"
                @applied="show(false)"
            />
        </PopoverContent>
    </Popover>
</template>
