<script setup lang="ts">
import { isBuiltin, type BuiltinComponent, type DateRangePicker } from '@halogenhq/core';
import { computed, inject } from 'vue';
import { LABELS_INSIDE } from '@/components/fields/field-label';
import { FieldLegend, FieldSet } from '@/components/ui/field';
import ControlPlaceholder from './control-placeholder.vue';
import LabelledPlaceholder from './labelled-placeholder.vue';

type Picker = Extract<BuiltinComponent, { component: 'DateTimePicker' }>;

const { component } = defineProps<{ component: DateRangePicker }>();
const labelsInside = inject(LABELS_INSIDE, false);
const ends = computed(() =>
    component.children.filter((child): child is Picker => isBuiltin(child) && child.component === 'DateTimePicker'),
);
</script>

<template>
    <FieldSet class="gap-2">
        <FieldLegend variant="label" :class="component.hiddenLabel ? 'sr-only' : undefined">
            {{ component.label }}
        </FieldLegend>
        <div aria-hidden="true" class="flex flex-wrap items-start gap-x-3 gap-y-2">
            <template v-for="{ name, label } in ends" :key="name">
                <LabelledPlaceholder v-if="labelsInside" :label="label" />
                <div v-else class="flex min-w-40 flex-col gap-1.5">
                    <span class="flex min-h-5 items-center text-sm font-medium">{{ label }}</span>
                    <ControlPlaceholder />
                </div>
            </template>
        </div>
    </FieldSet>
</template>
