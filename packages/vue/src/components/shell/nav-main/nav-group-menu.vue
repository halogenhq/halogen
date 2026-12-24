<script setup lang="ts">
import { mostUrgentBadge, type NavigationGroup } from '@halogenhq/core';
import { computed } from 'vue';
import Icon from '@/components/icon.vue';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { SidebarGroup, SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
import BadgeDot from './badge-dot.vue';
import NavBadge from './nav-badge.vue';
import NavIcon from './nav-icon.vue';
import NavLinkElement from './nav-link-element.vue';
import type { NavLink } from './use-nav-links';

const { group, links } = defineProps<{ group: NavigationGroup; links: NavLink[] }>();
const items = computed(() => links.flatMap((item) => [item, ...item.children]));
const isActive = computed(() => items.value.some((item) => item.active));
const badge = computed(() => mostUrgentBadge(items.value.flatMap((item) => (item.badge ? [item.badge] : []))));
</script>

<template>
    <SidebarGroup data-halogen-navigation-group="" data-halogen-state="collapsed">
        <SidebarMenu>
            <SidebarMenuItem>
                <DropdownMenu>
                    <SidebarMenuButton
                        :is-active="isActive"
                        :variant="isActive ? 'outline' : 'default'"
                        class="relative"
                        :tooltip="group.label ? { text: group.label, side: 'inline-end' } : undefined"
                    >
                        <template #render="{ props, children }">
                            <DropdownMenuTrigger v-bind="props"><component :is="children" /></DropdownMenuTrigger>
                        </template>
                        <Icon v-if="group.icon" :name="group.icon" />
                        <span>{{ group.label }}</span>
                    </SidebarMenuButton>
                    <BadgeDot v-if="badge" :badge="badge" />
                    <DropdownMenuContent side="inline-end" align="start" class="min-w-48">
                        <DropdownMenuGroup>
                            <DropdownMenuLabel>{{ group.label }}</DropdownMenuLabel>
                            <DropdownMenuItem
                                v-for="item in items"
                                :key="item.url"
                                data-halogen-navigation-item=""
                                :data-halogen-state="item.active ? 'active' : 'inactive'"
                            >
                                <template #render="{ props, children }">
                                    <NavLinkElement :item="item" v-bind="props">
                                        <component :is="children" />
                                    </NavLinkElement>
                                </template>
                                <NavIcon :link="item" />
                                <span class="flex-1">{{ item.label }}</span>
                                <NavBadge v-if="item.badge" :badge="item.badge" />
                            </DropdownMenuItem>
                        </DropdownMenuGroup>
                    </DropdownMenuContent>
                </DropdownMenu>
            </SidebarMenuItem>
        </SidebarMenu>
    </SidebarGroup>
</template>
