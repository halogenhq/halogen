<script setup lang="ts">
import type { CustomField } from '@halogenhq/core';
import { isTranslatable } from '@halogenhq/core/form-control';
import type { BuiltinControl, FormContext } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';
import LocaleFields from './locale-fields.vue';
import OneField from './one-field.vue';

const { component, context } = defineProps<{
    component: CustomField | BuiltinControl;
    context: FormContext;
}>();
// Fields joined into one control have no room for a second locale.
const second = useFormSelector(context.store, (form) =>
    isTranslatable(component) && !context.fused ? form.secondLocale : null,
);
</script>

<template>
    <OneField v-if="second === null" :component="component" :context="context" />
    <LocaleFields v-else :key="second" :component="component" :context="context" :second="second" />
</template>
