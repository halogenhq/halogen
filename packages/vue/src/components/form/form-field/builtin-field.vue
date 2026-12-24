<script setup lang="ts">
import type { FieldSnapshot } from '@halogenhq/core';
import { computed } from 'vue';
import BrowserSuspense from '@/components/browser-suspense.vue';
import PartSuspense from '@/components/suspense.vue';
import type { BuiltinControl, FormContext } from './context';
import EditorPlaceholder from './editor-placeholder.vue';
import FieldControl from './field-control.vue';
import FieldPlaceholder from './field-placeholder.vue';

// Holds its place with its label while its control's chunk loads.
const { component, context } = defineProps<{
    component: BuiltinControl;
    field: FieldSnapshot;
    context: FormContext;
}>();
const id = computed(() => (context.idPrefix ?? '') + component.name);
const isEditor = computed(
    () =>
        context.operation !== 'view' &&
        (component.component === 'RichEditor' ||
            component.component === 'MarkdownEditor' ||
            component.component === 'CodeEditor'),
);
</script>

<template>
    <BrowserSuspense v-if="isEditor">
        <FieldControl :component="component" :field="field" :context="context" />
        <template #fallback><EditorPlaceholder :id="id" :component="component" /></template>
    </BrowserSuspense>
    <PartSuspense v-else>
        <FieldControl :component="component" :field="field" :context="context" />
        <template #fallback><FieldPlaceholder :id="id" :component="component" /></template>
    </PartSuspense>
</template>
