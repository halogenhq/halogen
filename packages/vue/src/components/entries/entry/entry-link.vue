<script setup lang="ts">
import { isPanelUrl } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import { usePanel } from '@/lib/panel-context';

// A page of the panel opens with an Inertia visit.
const { url, newTab } = defineProps<{ url: string; newTab: boolean }>();

const panel = usePanel();
const classes = 'block min-w-0 underline underline-offset-4 [&_p]:text-primary-text';
</script>

<template>
    <a v-if="newTab" :href="url" target="_blank" rel="noopener noreferrer" :class="classes"><slot /></a>
    <Link v-else-if="isPanelUrl(url, panel.path)" :href="url" :class="classes"><slot /></Link>
    <a v-else :href="url" :class="classes"><slot /></a>
</template>
