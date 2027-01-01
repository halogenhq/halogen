<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';

// The host may name any address, and a visit can't leave the panel.
defineProps<{ href: string }>();
const isPanelUrl = useIsPanelUrl();
</script>

<template>
    <Link v-if="isPanelUrl(href)" :href="href"><slot /></Link>
    <a v-else :href="href"><slot /></a>
</template>
