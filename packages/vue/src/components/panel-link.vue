<script setup lang="ts">
import { rememberedUrl, subscribeToRememberedQueries } from '@halogenhq/core';
import { Link } from '@inertiajs/vue3';
import { onBeforeUnmount, onMounted, ref, computed } from 'vue';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';

// A link to a page of the panel, which opens a list or a dashboard on the query that the user left it with, so that the
// click and the prefetch on hover ask for the right page at once. The host may name an address outside the panel, as
// for its home, which no visit can follow.
const { href } = defineProps<{ href: string; prefetch?: boolean; cacheTags?: string[] }>();
const auth = useAuth();
const panel = usePanel();
const isPanelUrl = useIsPanelUrl();

// The server knows no remembered query, so the first render is the address alone.
const reads = ref(0);
const url = computed(() => (reads.value ? rememberedUrl({ auth: auth.value, panel: panel.value }, href) : href));
let stop: (() => void) | undefined;
onMounted(() => {
    stop = subscribeToRememberedQueries(() => reads.value++);
    reads.value++;
});
onBeforeUnmount(() => stop?.());
</script>

<template>
    <Link v-if="isPanelUrl(href)" :href="url" :prefetch="prefetch" :cache-tags="cacheTags"><slot /></Link>
    <a v-else :href="href"><slot /></a>
</template>
