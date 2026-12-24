<script setup lang="ts">
import { isCustomField, type CustomField } from '@halogenhq/core';
import { onPage } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import { BuiltinField, HostField, inGroup, type BuiltinControl, type FormContext } from '@/components/form/form-field';
import { useFormField } from '@/lib/use-form-store';
import FieldBox from './field-box.vue';

const { component, context } = defineProps<{ component: CustomField | BuiltinControl; context: FormContext }>();
const field = useFormField(context.store, () => component.name);
const shown = computed(() => inGroup(onPage(component, context.operation, field.value.state.required), context));
</script>

<template>
    <FieldBox :component="component" :state="field.state" :error="field.error" :context="context">
        <HostField v-if="isCustomField(shown)" :component="shown" :field="field" :context="context" />
        <BuiltinField v-else :component="shown" :field="field" :context="context" />
    </FieldBox>
</template>
