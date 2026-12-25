<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const RepeaterField = lazyPart(chunks.Repeater);
const BuilderField = lazyPart(chunks.Builder);
</script>

<script setup lang="ts">
import type { FieldState } from '@halogenhq/core';
import { isControlDisabled } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import type { FormContext, ListComponent } from './context';
import FieldPlaceholder from './field-placeholder.vue';

// Each item follows its own values, so the list draws again only as its items come, go or move.
const { component, state, context } = defineProps<{
    component: ListComponent;
    state: FieldState;
    error?: string;
    context: FormContext;
}>();
const id = computed(() => (context.idPrefix ?? '') + component.name);
const disabled = computed(() => isControlDisabled(component, state, context.operation, true));
</script>

<template>
    <PartSuspense>
        <RepeaterField
            v-if="component.component === 'Repeater'"
            :id="id"
            :component="component"
            :context="context"
            :error="error"
            :disabled="disabled"
        />
        <BuilderField v-else :id="id" :component="component" :context="context" :error="error" :disabled="disabled" />
        <template #fallback><FieldPlaceholder :id="id" :component="component" /></template>
    </PartSuspense>
</template>
