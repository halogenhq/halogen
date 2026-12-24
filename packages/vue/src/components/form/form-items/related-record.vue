<script setup lang="ts">
import type { RelatedLayout } from '@halogenhq/core';
import type { FormContext } from '@/components/form/form-field';
import { useItemContext } from '@/lib/use-item-context';
import { useNestedStore } from '@/lib/use-nested-store';
import FormLayout from './form-layout.vue';

// The layout's fields are the related record's, in a form of its own.
const { component, context } = defineProps<{ component: RelatedLayout; context: FormContext }>();
const { store } = context;
const record = useNestedStore(() => store.related(component.relationship.name));
const own = useItemContext(
    () => context,
    record,
    () => {
        const path = `${component.relationship.name}.`;
        return { idPrefix: `${context.idPrefix ?? ''}${path}`, fieldPath: `${context.fieldPath ?? ''}${path}` };
    },
);
</script>

<template>
    <FormLayout :component="component" :context="own" />
</template>
