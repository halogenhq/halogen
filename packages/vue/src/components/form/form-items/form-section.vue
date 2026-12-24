<script setup lang="ts">
import { hasError, type BuiltinComponent } from '@halogenhq/core';
import { fieldNames } from '@halogenhq/core/form-layout';
import { computed } from 'vue';
import SectionLayout from '@/components/fields/section.vue';
import type { FormContext } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';
import LaidOut from './laid-out.vue';

const { component, context } = defineProps<{
    component: Extract<BuiltinComponent, { component: 'Section' }>;
    context: FormContext;
}>();
const { store } = context;
const names = computed(() => fieldNames(component.children, context.operation));
const invalid = useFormSelector(store, (form) => names.value.some((name) => hasError(form.errors, name)));
const saves = useFormSelector(store, (form) => form.isEditing);
const saving = useFormSelector(store, (form) => form.processing || form.uploading);
const nested = computed(() => ({ ...context, nested: true }));
</script>

<template>
    <SectionLayout
        :component="component"
        :invalid="invalid"
        :saves="saves"
        :saving="saving"
        :nested="context.nested"
        @save="store.saveAlone(names)"
    >
        <LaidOut
            :components="component.children"
            :columns="component.columns"
            :context="nested"
            :toggle-rows="!!component.aside && context.operation !== 'view'"
        />
    </SectionLayout>
</template>
