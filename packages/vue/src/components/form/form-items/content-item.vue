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
import CalloutView from '@/components/layouts/callout.vue';
import { EmptyStateView, IconView, ImageView, TextView, UnorderedListView } from '@/components/layouts/content';
import PartSuspense from '@/components/suspense.vue';
import { useFormSelector } from '@/lib/use-form-store';

const { component, context } = defineProps<{ component: ContentComponent; context: FormContext }>();
const { store } = context;
const hidden = useFormSelector(store, (_, shown) => isHidden(component, shown, context.operation));
</script>

<template>
    <div :hidden="hidden" class="min-w-0">
        <CalloutView v-if="component.component === 'Callout'" :component="component" />
        <ActionsRow v-else-if="component.component === 'Actions'" :actions="component.actions" />
        <EmptyStateView v-else-if="component.component === 'EmptyState'" :component="component" />
        <TextView v-else-if="component.component === 'Text'" :component="component" />
        <IconView v-else-if="component.component === 'Icon'" :component="component" />
        <ImageView v-else-if="component.component === 'Image'" :component="component" />
        <UnorderedListView v-else-if="component.component === 'UnorderedList'" :component="component" />
        <PartSuspense v-else><AiAccessContent /></PartSuspense>
    </div>
</template>
