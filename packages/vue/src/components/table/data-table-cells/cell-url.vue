<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';

defineProps<{ url: string; newTab: boolean }>();
const isPanelUrl = useIsPanelUrl();

const classes =
    'relative hit-area rounded-sm pointer-coarse:z-1 underline-offset-4 hover:underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring';
</script>

<template>
    <a v-if="newTab" :href="url" target="_blank" rel="noopener noreferrer" :class="classes"><slot /></a>
    <Link v-else-if="isPanelUrl(url)" :href="url" :class="classes"><slot /></Link>
    <a v-else :href="url" :class="classes"><slot /></a>
</template>
