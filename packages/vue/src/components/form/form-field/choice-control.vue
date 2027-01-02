<script lang="ts">
import type { Component } from 'vue';
import CheckboxListField from '@/components/fields/checkbox-list.vue';
import RadioField from '@/components/fields/radio.vue';
import ToggleButtonsField from '@/components/fields/toggle-buttons.vue';

type Choice = Extract<FieldComponent, { component: 'CheckboxList' | 'Radio' | 'ToggleButtons' }>;

const FIELDS: Record<Choice['component'], Component> = {
    CheckboxList: CheckboxListField,
    Radio: RadioField,
    ToggleButtons: ToggleButtonsField,
};
</script>

<script setup lang="ts">
import { fieldUrl, type FieldComponent } from '@halogenhq/core';
import { offeredValue, optionsNotice, parentKeys, withGoneOptions } from '@halogenhq/core/choices';
import { computed } from 'vue';
import type { ControlEmits, ControlProps, FieldValue } from '@/components/fields/props';
import { FieldDescription } from '@/components/ui/field';
import { useTranslator } from '@/lib/i18n';
import { useDependentOptions } from '@/lib/use-dependent-options';
import { useOptionParents } from '@/lib/use-option-parents';
import type { FormContext } from './context';

// With `optionsFrom`, the field shows what the values of those fields offer, and only a choice among them.
const { component, value, disabled, path, context, ...control } = defineProps<
    ControlProps<Choice> & { path: string; context: FormContext }
>();
const emit = defineEmits<ControlEmits>();
const t = useTranslator();

const parent = useOptionParents(context.store, () => component.optionsFrom);
const parents = computed(() => parentKeys(component.optionsFrom, parent.value.value));
const found = useDependentOptions(
    () => (component.optionsFrom ? fieldUrl(context.optionsUrl, path, 'options', context.recordKey) : null),
    () => parents.value,
    () => value,
    (next) => emit('change', next),
);
const notice = computed(
    () =>
        found.value &&
        optionsNotice(found.value, t, parents.value === null && !disabled ? parent.label.value : undefined),
);
// One that the user unchecks stays, so that they can check it again.
const started = value;
const fixed = computed(() => withGoneOptions(component, [started, value]));
const shown = computed(() => ({
    component: found.value ? { ...component, options: found.value.options } : fixed.value,
    value: found.value ? offeredValue(value, found.value.options) : value,
    disabled: disabled || !!found.value?.loading,
    ...(component.component === 'CheckboxList' && { optionsUrl: context.optionsUrl, recordKey: context.recordKey }),
    ...(component.component !== 'ToggleButtons' && { notice: notice.value }),
}));
</script>

<template>
    <component
        :is="FIELDS[component.component]"
        v-bind="{ ...control, ...shown }"
        @change="(next: FieldValue) => emit('change', next)"
        @blur="emit('blur')"
    />
    <FieldDescription v-if="component.component === 'ToggleButtons' && notice" :role="notice.role">
        {{ notice.text }}
    </FieldDescription>
</template>
