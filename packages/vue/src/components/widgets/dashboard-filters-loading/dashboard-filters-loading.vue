<script setup lang="ts">
import { shownComponents, shownFields, type Form, type FormValues } from '@halogenhq/core';
import { computed } from 'vue';
import { applied, FILTERS_ROW } from './filters-row';
import { LabelledPlaceholder } from '@/components/form/field-placeholder';
import { Field } from '@/components/ui/field';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

// Each filter's label in its control's place, then the buttons' places, so that the widgets under the row stay where
// they are as the filters take it.
const { filters, values } = defineProps<{ filters: Form; values: FormValues }>();

const t = useTranslator();
const fields = computed(() =>
    shownFields(shownComponents(filters.components, 'create')).filter((field) => field.component !== 'Hidden'),
);
const buttons = computed(() => {
    const labels = [t('widgets.filters.apply')];
    if (Object.keys(applied(values)).length > 0) labels.push(t('widgets.filters.reset'));
    return labels;
});
</script>

<template>
    <div role="status" :aria-label="t('widgets.loading', { heading: t('widgets.filters.label') })" :class="FILTERS_ROW">
        <div :class="FILTERS_ROW">
            <Field v-for="field in fields" :key="field.name">
                <LabelledPlaceholder :label="field.label" />
            </Field>
        </div>
        <div class="flex flex-none gap-2">
            <Skeleton
                v-for="label in buttons"
                :key="label"
                class="h-8 border border-transparent px-2.5 text-sm font-medium"
            >
                <span class="invisible">{{ label }}</span>
            </Skeleton>
        </div>
    </div>
</template>
