<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';

// A page of the panel opens with an Inertia visit.
const { url, newTab } = defineProps<{ url: string; newTab: boolean }>();

const isPanelUrl = useIsPanelUrl();
const classes = 'block min-w-0 underline underline-offset-4 [&_p]:text-primary-text';
</script>

<template>
    <a v-if="newTab" :href="url" target="_blank" rel="noopener noreferrer" :class="classes"><slot /></a>
    <Link v-else-if="isPanelUrl(url)" :href="url" :class="classes"><slot /></Link>
    <a v-else :href="url" :class="classes"><slot /></a>
</template>
