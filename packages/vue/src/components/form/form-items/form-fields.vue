<script setup lang="ts">
import { useTemplateRef } from 'vue';
import { GridLayout } from '@/components/fields/grid';
import type { FormContext } from '@/components/form/form-field';
import { elementOf } from '@/lib/element-of';
import { useFocusFirstError } from '@/lib/use-focus-first-error';
import { useFormSelector } from '@/lib/use-form-store';
import FormCards from './form-cards.vue';
import FormItems from './items.vue';
import { useAutofocus } from './use-autofocus';

const { context, autofocus } = defineProps<{
    context: FormContext;
    fillsPage?: boolean;
    autofocus?: string;
    row?: boolean;
}>();
const { store } = context;
const components = useFormSelector(store, (form) => form.components);
// The form's own save moves no focus, since the user goes on typing.
const submitting = useFormSelector(store, (form) => form.processing && form.autosave !== 'saving');
const failed = useFormSelector(store, (form) => Object.keys(form.errors).length > 0);
const focused = useFormSelector(store, (form) => form.fields.find((field) => field.autofocus)?.name);

const line = useTemplateRef('line');
const grid = useTemplateRef('grid');
useFocusFirstError(() => line.value ?? elementOf(grid.value), submitting, failed);
useAutofocus(() => (context.operation === 'view' ? undefined : (autofocus ?? focused.value)));
</script>

<template>
    <div
        v-if="row"
        ref="line"
        data-halogen-form=""
        :data-operation="context.operation"
        class="flex min-w-0 flex-wrap items-start gap-x-3 gap-y-2"
    >
        <FormItems :components="components" :columns="context.columns" fallback="full" :context="context" wraps />
    </div>
    <GridLayout v-else ref="grid" :columns="context.columns" data-halogen-form="" :data-operation="context.operation">
        <FormCards v-if="fillsPage" :components="components" :context="context" />
        <FormItems v-else :components="components" :columns="context.columns" fallback="full" :context="context" />
    </GridLayout>
</template>
