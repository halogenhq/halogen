<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const DateRangePickerField = lazyPart(chunks.DateRangePicker);
</script>

<script setup lang="ts">
import { isBuiltin, type BuiltinComponent, type DateRangePicker } from '@halogenhq/core';
import { controlProps, onPage } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import type { RangeEnd } from '@/components/fields/date-range-picker.vue';
import { RangeFieldPlaceholder } from '@/components/form/field-placeholder';
import PartSuspense from '@/components/suspense.vue';
import { useFormField } from '@/lib/use-form-store';
import type { FormContext } from './context';

type Picker = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

// Each end is a field of the store, which writes its own column and shows its own error.
const { component, context } = defineProps<{ component: DateRangePicker; context: FormContext }>();
const pickers = computed(() =>
    component.children.filter((child): child is Picker => isBuiltin(child) && child.component === 'DateTimePicker'),
);

function useRangeEnd(index: number) {
    const field = useFormField(context.store, () => pickers.value[index].name);
    return computed((): RangeEnd => {
        const shown = onPage(pickers.value[index], context.operation, field.value.state.required);
        const { onChange, onBlur, ...props } = controlProps(shown, field.value, context, false);
        return { component: shown, ...props, change: onChange, blur: onBlur };
    });
}
const start = useRangeEnd(0);
const end = useRangeEnd(1);
</script>

<template>
    <PartSuspense>
        <DateRangePickerField :component="component" :start="start" :end="end" />
        <template #fallback><RangeFieldPlaceholder :component="component" /></template>
    </PartSuspense>
</template>
