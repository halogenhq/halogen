<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const WizardLayout = lazyPart(chunks.Wizard);
</script>

<script setup lang="ts">
import type { BuiltinComponent, Component } from '@halogenhq/core';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import PartSuspense from '@/components/suspense.vue';
import { useFormSelector } from '@/lib/use-form-store';
import LaidOut from './laid-out.vue';
import LayoutPlaceholder from './layout-placeholder.vue';
import { isStep, useFormParts } from './use-form-parts';

const { component, context } = defineProps<{
    component: Extract<BuiltinComponent, { component: 'Wizard' }>;
    context: FormContext;
}>();
const { store } = context;
const parts = useFormParts(
    () => component.children as Component[],
    isStep,
    () => context,
);
const steps = computed(() => parts.value.map(({ part, fields, errors }) => ({ step: part, fields, errors })));
const validating = useFormSelector(store, (form) => form.validating);
const processing = useFormSelector(store, (form) => form.processing);
</script>

<template>
    <PartSuspense>
        <WizardLayout
            :component="component"
            :operation="context.operation"
            :steps="steps"
            :validate="store.validate"
            :validating="validating"
            :processing="processing"
        >
            <template #step="{ step }">
                <LaidOut :components="step.children" :columns="step.columns" :context="context" />
            </template>
        </WizardLayout>
        <template #fallback><LayoutPlaceholder /></template>
    </PartSuspense>
</template>
