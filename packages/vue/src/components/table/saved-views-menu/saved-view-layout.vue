<script setup lang="ts">
import type { SavedViews, TableLayout } from '@halogenhq/core';
import { activeView } from '@halogenhq/core/table';
import { onMounted } from 'vue';

// Lays the table out as the user's default view does when a visit without a query opens the list with it.
const { views, url } = defineProps<{ views: SavedViews; url: string }>();
const emit = defineEmits<{ layout: [layout: TableLayout] }>();
onMounted(() => {
    const active = activeView(views.views, url);
    if (active?.isDefault && active.isOwn && active.state.layout) emit('layout', active.state.layout);
});
</script>

<template>
    <!-- Draws nothing. -->
</template>
