<script setup lang="ts">
import { hasError, type BuiltinComponent } from '@halogenhq/core';
import { fieldNames } from '@halogenhq/core/form-layout';
import { rowColumns } from '@halogenhq/core/grid';
import { isBlank } from '@halogenhq/core/table';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import { FusedGroupLayout } from '@/components/layouts/fused-group';
import { useFormSelector } from '@/lib/use-form-store';
import OwnColumns from './own-columns.vue';

const { component, context } = defineProps<{
    component: Extract<BuiltinComponent, { component: 'FusedGroup' }>;
    context: FormContext;
}>();
const { store } = context;
const names = computed(() => fieldNames(component.children, context.operation));
const errors = useFormSelector(store, (form) =>
    names.value.flatMap((name) => (hasError(form.errors, name) ? [form.errors[name]] : [])),
);
const blank = useFormSelector(store, (form) => names.value.every((name) => isBlank(form.values[name])));
const fused = computed(() => ({ ...context, fused: true }));
</script>

<template>
    <FusedGroupLayout :component="component" :errors="errors" :read-only="context.operation === 'view'" :blank="blank">
        <OwnColumns :components="component.children" :columns="rowColumns(component)" :context="fused" />
    </FusedGroupLayout>
</template>
