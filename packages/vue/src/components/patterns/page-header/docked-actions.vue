<script setup lang="ts">
import type { DockPlace } from './context';
import PageActionsBar from './page-actions-bar.vue';

// Draws the actions where `usePageDock` puts them, or in place without one.
const { place } = defineProps<{ place?: DockPlace }>();
</script>

<template>
    <Teleport v-if="place" :to="place.to">
        <PageActionsBar v-if="place.hasBar" is-dock><slot /></PageActionsBar>
        <slot v-else />
    </Teleport>
    <slot v-else />
</template>
