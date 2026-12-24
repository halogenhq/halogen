<script setup lang="ts">
import type { NavigationGroup } from '@halogenhq/core';
import { ChevronRightIcon } from '@lucide/vue';
import AliasedIcon from '@/components/aliased-icon.vue';
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
import { SidebarGroup, SidebarGroupLabel } from '@/components/ui/sidebar';
import NavLinks from './nav-links.vue';
import type { NavLink } from './use-nav-links';

const { group, links, collapsed } = defineProps<{
    group: NavigationGroup;
    links: NavLink[];
    collapsed: boolean;
}>();
const open = defineModel<boolean>('open', { required: true });
</script>

<template>
    <SidebarGroup v-if="!group.collapsible" data-halogen-navigation-group="" data-halogen-state="expanded">
        <SidebarGroupLabel>{{ group.label }}</SidebarGroupLabel>
        <NavLinks :collapsed="collapsed" :links="links" />
    </SidebarGroup>
    <Collapsible v-else v-model:open="open">
        <template #render="{ props, children }">
            <SidebarGroup
                data-halogen-navigation-group=""
                :data-halogen-state="open ? 'expanded' : 'collapsed'"
                v-bind="props"
            >
                <component :is="children" />
            </SidebarGroup>
        </template>
        <SidebarGroupLabel class="group/label w-full hover:bg-sidebar-accent hover:text-sidebar-accent-foreground">
            <template #render="{ props, children }">
                <CollapsibleTrigger v-bind="props"><component :is="children" /></CollapsibleTrigger>
            </template>
            <span>{{ group.label }}</span>
            <AliasedIcon
                alias="sidebarGroupCollapseButton"
                :fallback="ChevronRightIcon"
                class="ms-auto transition-transform group-data-open/label:rotate-90 rtl:rotate-180 rtl:group-data-open/label:rotate-90"
            />
        </SidebarGroupLabel>
        <CollapsibleContent><NavLinks :collapsed="collapsed" :links="links" /></CollapsibleContent>
    </Collapsible>
</template>
