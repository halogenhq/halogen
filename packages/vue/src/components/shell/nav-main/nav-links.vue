<script setup lang="ts">
import { SidebarMenu } from '@/components/ui/sidebar';
import NavItem from './nav-item.vue';
import type { NavLink } from './use-nav-links';

const { collapsed, links } = defineProps<{ collapsed: boolean; links: NavLink[] }>();
</script>

<template>
    <SidebarMenu>
        <NavItem v-for="item in links" :key="item.url" :collapsed="collapsed" :item="item" />
    </SidebarMenu>
</template>
