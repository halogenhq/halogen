<script setup lang="ts">
import { countTone } from '@halogenhq/core';
import { computed } from 'vue';
import { SidebarMenuBadge, SidebarMenuSubButton, SidebarMenuSubItem } from '@/components/ui/sidebar';
import { cn } from '@/lib/cn';
import BadgeLabel from './badge-label.vue';
import NavLinkElement from './nav-link-element.vue';
import type { NavLink } from './use-nav-links';

const { item } = defineProps<{ item: NavLink }>();
const badge = computed(() => (item.badge ? `nav-badge-${item.url}` : undefined));
</script>

<template>
    <SidebarMenuSubItem data-halogen-navigation-item="" :data-halogen-state="item.active ? 'active' : 'inactive'">
        <SidebarMenuSubButton :is-active="item.active" :class="cn('relative', badge && 'pe-8')">
            <template #render="{ props, children }">
                <NavLinkElement :item="item" :aria-describedby="badge" v-bind="props">
                    <component :is="children" />
                </NavLinkElement>
            </template>
            <span>{{ item.label }}</span>
        </SidebarMenuSubButton>
        <SidebarMenuBadge v-if="item.badge" :id="badge" :class="countTone(item.badge)">
            <BadgeLabel :badge="item.badge" />
        </SidebarMenuBadge>
    </SidebarMenuSubItem>
</template>
