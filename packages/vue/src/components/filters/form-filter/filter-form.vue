<script setup lang="ts">
import { sameJson } from '@halogenhq/core';
import { formFilterState, formFilterValue } from '@halogenhq/core/filters';
import { watch } from 'vue';
import type { FormQueryFilter } from './filter';
import type { FilterEmits, FilterProps } from '@/components/filters/filter-select';
import FormRenderer from '@/components/form/form-renderer.vue';
import { useFormSelector, useFormStore } from '@/lib/use-form-store';

const { filter, value, applied, form: held, labelId, optionsUrl } = defineProps<FilterProps<FormQueryFilter>>();
const emit = defineEmits<FilterEmits>();

const { record, optionLabels } = formFilterState(value, applied, held);
const store = useFormStore(() => ({ components: filter.form.components, operation: 'create', record }));
const submitted = useFormSelector(store, (form) => form.submitted);
watch(
    submitted,
    (values) => {
        const next = formFilterValue(values);
        // A decoded value may read otherwise than the text that it came from, as 5 and "05" do.
        emit('change', sameJson(next, formFilterValue(record)) ? value : next);
    },
    { immediate: true, flush: 'post' },
);
</script>

<template>
    <div role="group" :aria-labelledby="labelId">
        <FormRenderer
            :store="store"
            :resource-url="`${optionsUrl}/filters/${encodeURIComponent(filter.name)}`"
            :option-labels="optionLabels"
            :columns="filter.form.columns"
        />
    </div>
</template>
