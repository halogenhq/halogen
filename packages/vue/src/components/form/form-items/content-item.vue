<script lang="ts">
import { chunks } from '@/components/form/form-chunks';
import { lazyPart } from '@/lib/lazy';

const AiAccessContent = lazyPart(chunks.AiAccess);
</script>

<script setup lang="ts">
import type { ContentComponent } from '@halogenhq/core';
import { isHidden } from '@halogenhq/core/form-layout';
import { ActionsRow } from '@/components/fields/form-actions';
import type { FormContext } from '@/components/form/form-field';
import StaticContentView from '@/components/layouts/static-content.vue';
import PartSuspense from '@/components/suspense.vue';
import { useFormSelector } from '@/lib/use-form-store';

const { component, context } = defineProps<{ component: ContentComponent; context: FormContext }>();
const { store } = context;
const hidden = useFormSelector(store, (_, shown) => isHidden(component, shown, context.operation));
</script>

<template>
    <div :hidden="hidden" class="min-w-0">
        <ActionsRow v-if="component.component === 'Actions'" :actions="component.actions" />
        <PartSuspense v-else-if="component.component === 'AiAccess'"><AiAccessContent /></PartSuspense>
        <StaticContentView v-else :component="component" />
    </div>
</template>
