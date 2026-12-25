<script setup lang="ts">
import { isRelated, type LayoutComponent } from '@halogenhq/core';
import { isHidden } from '@halogenhq/core/form-layout';
import { computed } from 'vue';
import type { FormContext } from '@/components/form/form-field';
import { useFormSelector } from '@/lib/use-form-store';
import FormLayout from './form-layout.vue';
import RelatedRecord from './related-record.vue';

// A layout or a content component that its conditions hide stays mounted, as its fields, which carry the conditions
// too.
const { component, context } = defineProps<{ component: LayoutComponent; context: FormContext }>();
const { store } = context;
const hidden = useFormSelector(store, (_, shown) => isHidden(component, shown, context.operation));
const inner = computed(() =>
    'inlineLabel' in component && component.inlineLabel ? { ...context, inlineLabel: true } : context,
);
</script>

<template>
    <div :hidden="hidden" class="min-w-0">
        <RelatedRecord v-if="isRelated(component)" :component="component" :context="inner" />
        <FormLayout v-else :component="component" :context="inner" />
    </div>
</template>
