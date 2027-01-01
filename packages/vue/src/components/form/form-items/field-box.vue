<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// The assistant's suggestion for a field, which only a form that got one loads.
const FieldSuggestion = lazyPart(() => import('@/components/form/suggestions/field-suggestion.vue'));
</script>

<script setup lang="ts">
import type { FieldState, FormField } from '@halogenhq/core';
import { inlineLabel } from '@halogenhq/core/form-control';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import PartSuspense from '@/components/suspense.vue';
import { cn } from '@/lib/cn';
import { useFormSelector } from '@/lib/use-form-store';

const { component, context } = defineProps<{
    component: FormField;
    state: FieldState;
    error?: string;
    context: FormContext;
}>();
const { store } = context;
const suggested = useFormSelector(store, (_, shown) => !!shown.getField(component.name).suggestion);
const link = computed(() => context.labelLinks?.[component.name]);
</script>

<template>
    <div
        :hidden="state.hidden"
        :data-halogen-field="component.component"
        :data-halogen-state="error ? 'invalid' : 'valid'"
        :class="cn('min-w-0', link && 'relative', inlineLabel(component, context))"
    >
        <slot />
        <span v-if="link" class="absolute end-0 top-0 flex h-5 items-center"><component :is="link" /></span>
        <PartSuspense v-if="suggested">
            <FieldSuggestion :id="(context.idPrefix ?? '') + component.name" :store="store" :component="component" />
        </PartSuspense>
    </div>
</template>
