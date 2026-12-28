<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const SelectField = lazyPart(chunks.Select);
</script>

<script setup lang="ts">
import {
    optionParent,
    siblingChoices,
    type FieldComponent,
    type OptionLabel,
    type SelectOption,
} from '@halogenhq/core';
import { computed } from 'vue';
import type { ControlEmits, ControlProps } from '@/components/fields/props';
import { useFormSelector } from '@/lib/use-form-store';
import type { FormContext } from './context';

type Select = Extract<FieldComponent, { component: 'Select' }>;

// Options that a live field's hook set, `patched`, replace the select's own, including those it would search or load.
// What the other items of its list chose may be shown but not chosen.
const { component, patched, context, ...control } = defineProps<
    ControlProps<Select> & {
        patched?: SelectOption[];
        path: string;
        optionLabel?: OptionLabel;
        context: FormContext;
    }
>();
const emit = defineEmits<ControlEmits>();
const { store } = context;

const from = computed(() => {
    const { optionsFrom } = component;
    return typeof optionsFrom === 'string' ? [optionsFrom] : (optionsFrom ?? []);
});
const parents = useFormSelector(store, (form) => from.value.map((parent) => optionParent(form, parent).value));
const parentValue = computed(() => {
    if (typeof component.optionsFrom === 'string') return parents.value[0];
    return component.optionsFrom ? parents.value : undefined;
});
const parentLabel = useFormSelector(store, (form) =>
    from.value[0] === undefined ? undefined : optionParent(form, from.value[0]).label,
);
const taken = useFormSelector(store, (form) =>
    component.distinctSiblingOptions
        ? siblingChoices(
              form.siblings.map((sibling) => sibling[component.name]),
              form.values[component.name],
          )
        : [],
);

const shown = computed((): Select => {
    const disabledOptions = [...(component.disabledOptions ?? []), ...taken.value];
    if (!patched) return { ...component, disabledOptions };
    return {
        ...component,
        options: patched,
        optionGroups: [],
        relationship: undefined,
        optionsFrom: undefined,
        optionsSource: undefined,
        disabledOptions,
    };
});
</script>

<template>
    <SelectField
        v-bind="control"
        :component="shown"
        :options-url="context.optionsUrl"
        :parent-value="parentValue"
        :parent-label="parentLabel"
        :record-key="context.recordKey"
        @change="(value) => emit('change', value)"
        @blur="emit('blur')"
    />
</template>
