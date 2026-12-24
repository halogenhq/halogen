<script setup lang="ts">
import type { EmptyState as EmptyStateComponent } from '@halogenhq/core';
import Icon from '@/components/icon.vue';
import EmptyState from '@/components/patterns/empty-state.vue';

defineProps<{ component: EmptyStateComponent }>();
</script>

<template>
    <!-- Dashed, since the form's own content surrounds the place that it holds. A heading of the page or of its section
    names the place. -->
    <EmptyState
        :title="component.heading"
        title-as="p"
        :description="component.description ?? undefined"
        class="rounded-lg border border-dashed"
    >
        <template v-if="component.icon" #icon><Icon :name="component.icon" /></template>
    </EmptyState>
</template>
