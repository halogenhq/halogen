<script setup lang="ts">
import { FileTextIcon, LayoutGridIcon } from '@lucide/vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import Icon from '@/components/icon.vue';
import type { NavLink } from './use-nav-links';

const { link } = defineProps<{ link: Pick<NavLink, 'icon' | 'isDashboard'> }>();
</script>

<template>
    <AliasedIcon v-if="link.isDashboard" alias="dashboardNavigationItem" :fallback="LayoutGridIcon" />
    <Icon v-else-if="link.icon" :name="link.icon" />
    <FileTextIcon v-else />
</template>
