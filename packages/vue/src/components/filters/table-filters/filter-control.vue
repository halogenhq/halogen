<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The controls that only some lists draw load with the first list that has one: the date filter's calendar, the query
// builder and a custom filter's form.
const DateFilter = lazyPart(() => import('@/components/filters/date-filter.vue'));
const QueryBuilderFilter = lazyPart(() => import('@/components/filters/query-builder/query-builder.vue'));
const FormFilter = lazyPart(() => import('@/components/filters/form-filter/form-filter.vue'));
</script>

<script setup lang="ts">
import { isBuiltinFilter, isCustomFilter } from '@halogenhq/core/filters';
import { computed, useId } from 'vue';
import { hasForm } from './props';
import type { FilterEmits, FilterProps } from '@/components/filters/filter-select';
import QueryFilter from '@/components/filters/query-filter.vue';
import SelectFilter from '@/components/filters/select-filter.vue';
import TernaryFilter from '@/components/filters/ternary-filter.vue';
import HostComponent from '@/components/host-component.vue';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';

const { filter, value, applied, form, labels, optionsUrl } = defineProps<Omit<FilterProps, 'labelId' | 'popup'>>();
const emit = defineEmits<FilterEmits>();

const labelId = useId();
const custom = computed(() => (isCustomFilter(filter) ? filter : null));
const builtin = computed(() => (isBuiltinFilter(filter) ? filter : null));
// A checkbox or a switch has its label beside it instead of above.
const choice = computed(() =>
    builtin.value?.component === 'QueryFilter' && !hasForm(builtin.value) ? builtin.value : null,
);
const formed = computed(() =>
    builtin.value?.component === 'QueryFilter' && hasForm(builtin.value) ? builtin.value : null,
);
const control = computed(() => ({
    value,
    applied,
    form,
    labels,
    optionsUrl,
    labelId,
    onChange: (next: typeof value) => emit('change', next),
}));
</script>

<template>
    <div v-if="choice" class="flex flex-col justify-end"><QueryFilter v-bind="control" :filter="choice" /></div>
    <div
        v-else-if="builtin || custom"
        :class="cn('flex min-w-0 flex-col gap-1.5', filter.component === 'QueryBuilder' && 'col-span-full')"
    >
        <span :id="labelId" class="text-sm font-medium">{{ filter.label }}</span>
        <HostComponent
            v-if="custom"
            :name="custom.component"
            :props="{ filter: custom, props: custom.props, value, onChange: control.onChange, labelId }"
        >
            <template #fallback><Skeleton aria-hidden="true" class="h-8 w-full" /></template>
        </HostComponent>
        <TernaryFilter
            v-else-if="builtin?.component === 'TernaryFilter' || builtin?.component === 'TrashedFilter'"
            v-bind="control"
            :filter="builtin"
        />
        <SelectFilter v-else-if="builtin?.component === 'SelectFilter'" v-bind="control" :filter="builtin" />
        <PartSuspense v-else-if="formed">
            <FormFilter v-bind="control" :filter="formed" />
            <template #fallback><Skeleton aria-hidden="true" class="h-8 w-full" /></template>
        </PartSuspense>
        <PartSuspense v-else-if="builtin?.component === 'QueryBuilder'">
            <QueryBuilderFilter v-bind="control" :filter="builtin" />
            <template #fallback><Skeleton aria-hidden="true" class="h-24 w-full" /></template>
        </PartSuspense>
        <PartSuspense v-else-if="builtin?.component === 'DateFilter'">
            <DateFilter v-bind="control" :filter="builtin" />
            <template #fallback><Skeleton aria-hidden="true" class="h-8 w-full" /></template>
        </PartSuspense>
    </div>
</template>
