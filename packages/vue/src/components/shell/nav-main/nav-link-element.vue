<script setup lang="ts">
import { linkCacheTags } from '@halogenhq/core';
import { computed } from 'vue';
import PanelLink from '@/components/panel-link.vue';
import { usePanel } from '@/lib/panel-context';
import { useIsPanelUrl } from '@/lib/use-is-panel-url';
import type { NavLink } from './use-nav-links';

const { item } = defineProps<{ item: Pick<NavLink, 'url' | 'newTab' | 'active'> }>();
const panel = usePanel();
const isPanelUrl = useIsPanelUrl();
const current = computed(() => (item.active ? 'page' : undefined));
</script>

<template>
    <a v-if="item.newTab" :href="item.url" :aria-current="current" target="_blank" rel="noopener noreferrer"
        ><slot
    /></a>
    <PanelLink
        v-else-if="isPanelUrl(item.url)"
        :href="item.url"
        :aria-current="current"
        prefetch
        :cache-tags="linkCacheTags(panel.path, item.url)"
        ><slot
    /></PanelLink>
    <a v-else :href="item.url" :aria-current="current"><slot /></a>
</template>
