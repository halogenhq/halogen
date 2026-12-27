<script setup lang="ts">
import type { StaticContent } from '@halogenhq/core';
import CalloutView from '@/components/layouts/callout.vue';
import { EmptyStateView, IconView, ImageView, TextView, UnorderedListView } from '@/components/layouts/content';

defineProps<{ component: StaticContent }>();
</script>

<template>
    <CalloutView v-if="component.component === 'Callout'" :component="component" />
    <EmptyStateView v-else-if="component.component === 'EmptyState'" :component="component" />
    <TextView v-else-if="component.component === 'Text'" :component="component" />
    <IconView v-else-if="component.component === 'Icon'" :component="component" />
    <ImageView v-else-if="component.component === 'Image'" :component="component" />
    <UnorderedListView v-else :component="component" />
</template>
