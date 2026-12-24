<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const AddFilterMenu = lazyPart(() => import('@/components/filters/add-filter-menu.vue'));
</script>

<script setup lang="ts">
import { sameJson, type Filter, type FilterForm, type FilterValue } from '@halogenhq/core';
import { changedFilters, filtersFormParts, shownFilters, type FilterLabels } from '@halogenhq/core/filters';
import { gridColumns } from '@halogenhq/core/grid';
import { computed, onBeforeUnmount, ref, shallowRef, useTemplateRef, watch } from 'vue';
import FilterControl from './filter-control.vue';
import FiltersSection from './filters-section.vue';
import { isWritten, type FiltersTable } from './props';
import { GridLayout } from '@/components/fields/grid';
import { Button } from '@/components/patterns/button';
import StatusBadge from '@/components/patterns/status-badge.vue';
import PartSuspense from '@/components/suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

// How long, in milliseconds, a live list waits for the user to stop writing a rule or a form's field.
const WRITING_DELAY = 500;

const { table, values, labels, forms, optionsUrl, deferred, body } = defineProps<{
    table: FiltersTable;
    values: Record<string, FilterValue>;
    labels: FilterLabels;
    forms?: Record<string, FilterForm>;
    optionsUrl: string;
    // A change waits for Apply, which then runs one list query for every change.
    deferred: boolean;
    // The class of the filters' box in a dialog, where it alone scrolls and Apply stays in reach.
    body?: string;
}>();
const emit = defineEmits<{ apply: [values: Record<string, FilterValue>]; applied: [] }>();

const t = useTranslator();
const form = useTemplateRef('form');
defineExpose({ submit: () => form.value?.requestSubmit() });

const draft = shallowRef(values);
const added = ref<string[]>([]);
// What the list filters by, or is about to.
let applied = values;
watch(
    () => values,
    (next, seen) => {
        applied = next;
        if (!sameJson(next, seen)) draft.value = next;
    },
);

let timer: ReturnType<typeof setTimeout> | undefined;
onBeforeUnmount(() => clearTimeout(timer));

function apply(next: Record<string, FilterValue>) {
    clearTimeout(timer);
    if (changedFilters(applied, next) === 0) return;
    applied = next;
    emit('apply', next);
}

function change(filter: Filter, value: FilterValue | undefined) {
    const next = { ...draft.value };
    if (value === undefined) delete next[filter.name];
    else next[filter.name] = value;
    draft.value = next;
    if (deferred) return;
    clearTimeout(timer);
    if (isWritten(filter)) timer = setTimeout(() => apply(next), WRITING_DELAY);
    else apply(next);
}

function submit() {
    apply(draft.value);
    emit('applied');
}

const shown = computed(() => shownFilters(table.filters, draft.value, added.value));
const addable = computed(() => table.filters.filter((filter) => !shown.value.includes(filter)));
const changes = computed(() => changedFilters(values, draft.value));
const maxHeight = computed(() => table.filtersFormMaxHeight ?? undefined);
const parts = computed(() =>
    filtersFormParts(shown.value, table.filtersFormSchema).map(({ part, filters }) => ({
        section: part?.kind === 'section' ? part : undefined,
        columns: gridColumns(part?.columns ?? table.filtersFormColumns),
        filters,
    })),
);
</script>

<template>
    <form ref="form" novalidate :class="body ? 'contents' : 'flex flex-col gap-3'" @submit.prevent="submit">
        <div
            :class="cn('flex flex-col gap-4', body ?? (maxHeight && '-m-1 overflow-y-auto p-1'))"
            :style="{ maxHeight }"
        >
            <FiltersSection v-for="(part, index) in parts" :key="index" :section="part.section">
                <GridLayout :columns="part.columns" class="gap-x-4 gap-y-3">
                    <FilterControl
                        v-for="filter in part.filters"
                        :key="filter.name"
                        :filter="filter"
                        :value="draft[filter.name]"
                        :applied="values[filter.name]"
                        :form="forms?.[filter.name]"
                        :labels="labels[filter.name] ?? {}"
                        :options-url="optionsUrl"
                        @change="(value) => change(filter, value)"
                    />
                </GridLayout>
            </FiltersSection>
        </div>
        <!-- A sidebar scrolls on its own, with Apply always in reach. -->
        <div
            v-if="addable.length > 0 || deferred"
            :class="
                cn(
                    'flex flex-wrap items-center gap-2',
                    deferred && 'in-[aside]:sticky in-[aside]:bottom-0 in-[aside]:bg-card in-[aside]:py-2',
                )
            "
        >
            <PartSuspense v-if="addable.length > 0">
                <AddFilterMenu :filters="addable" @add="(name: string) => (added = [...added, name])">
                    <template #trigger="{ props, children }">
                        <Button type="button" variant="outline" v-bind="props"><component :is="children" /></Button>
                    </template>
                </AddFilterMenu>
                <template #fallback><Skeleton aria-hidden="true" class="h-8 w-28" /></template>
            </PartSuspense>
            <Button v-if="deferred" type="submit" class="ms-auto">
                {{ t('table.filters.apply') }}
                <StatusBadge v-if="changes > 0">
                    <span aria-hidden="true">{{ changes }}</span>
                    <span class="sr-only">{{ t('table.filters.changes', { count: changes }) }}</span>
                </StatusBadge>
            </Button>
        </div>
    </form>
</template>
