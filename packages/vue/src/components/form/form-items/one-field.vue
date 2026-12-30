<script setup lang="ts">
import { isCustomField, type CustomField } from '@halogenhq/core';
import { inShownLocale, isTranslatable, onPage, shownLocales } from '@halogenhq/core/form-control';
import { computed, provide } from 'vue';
import { FORM_STORE } from '@/components/fields/form-actions';
import { BuiltinField, HostField, inGroup, type BuiltinControl, type FormContext } from '@/components/form/form-field';
import { useTranslator } from '@/lib/i18n';
import { useFormField, useFormSelector } from '@/lib/use-form-store';
import FieldBox from './field-box.vue';

const { component, context } = defineProps<{
    component: CustomField | BuiltinControl;
    context: FormContext;
}>();
const t = useTranslator();
const field = useFormField(context.store, () => component.name);
const locales = useFormSelector(context.store, shownLocales);
const shown = computed(() =>
    inGroup(inShownLocale(onPage(component, context.operation, field.value.state.required), locales.value, t), context),
);
// The actions of a translatable field write the locale that it shows.
if (isTranslatable(component)) provide(FORM_STORE, context.store);
</script>

<template>
    <FieldBox :component="component" :state="field.state" :error="field.error" :context="context">
        <HostField v-if="isCustomField(shown)" :component="shown" :field="field" :context="context" />
        <BuiltinField v-else :component="shown" :field="field" :context="context" />
    </FieldBox>
</template>
