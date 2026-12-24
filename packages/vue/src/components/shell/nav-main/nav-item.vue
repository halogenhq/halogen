<script setup lang="ts">
import { countTone } from '@halogenhq/core';
import { computed } from 'vue';
import { SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub } from '@/components/ui/sidebar';
import { cn } from '@/lib/cn';
import BadgeDot from './badge-dot.vue';
import BadgeLabel from './badge-label.vue';
import NavChild from './nav-child.vue';
import NavIcon from './nav-icon.vue';
import NavLinkElement from './nav-link-element.vue';
import type { NavLink } from './use-nav-links';

const { item, collapsed } = defineProps<{ item: NavLink; collapsed: boolean }>();
const badge = computed(() => (item.badge ? `nav-badge-${item.url}` : undefined));
const isActive = computed(() => item.active || (collapsed && item.childActive));
</script>

<template>
    <SidebarMenuItem data-halogen-navigation-item="" :data-halogen-state="item.active ? 'active' : 'inactive'">
        <SidebarMenuButton
            :is-active="isActive"
            :variant="isActive ? 'outline' : 'default'"
            :tooltip="collapsed ? { text: item.label, side: 'inline-end' } : undefined"
            :class="cn('relative', badge && 'pe-8')"
        >
            <template #render="{ props, children }">
                <NavLinkElement :item="item" :aria-describedby="badge" v-bind="props">
                    <component :is="children" />
                </NavLinkElement>
            </template>
            <NavIcon :link="item" />
            <span>{{ item.label }}</span>
        </SidebarMenuButton>
        <template v-if="item.badge">
            <SidebarMenuBadge :id="badge" :class="countTone(item.badge)">
                <BadgeLabel :badge="item.badge" />
            </SidebarMenuBadge>
            <BadgeDot :badge="item.badge" />
        </template>
        <SidebarMenuSub v-if="item.children.length > 0" class="border-s-0">
            <NavChild v-for="child in item.children" :key="child.url" :item="child" />
        </SidebarMenuSub>
    </SidebarMenuItem>
</template>
