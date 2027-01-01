<script setup lang="ts">
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { EnvironmentBadge } from '@/components/environment-indicator';
import PanelLink from '@/components/panel-link.vue';
import { RenderHook } from '@/components/render-hook';
import { NavMain } from '@/components/shell/nav-main';
import { NavUser } from '@/components/shell/nav-user';
import {
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
} from '@/components/ui/sidebar';
import { cn } from '@/lib/cn';
import { usePanel } from '@/lib/panel-context';
import { useShellSidebar } from '@/lib/use-shell-sidebar';
import TenantMenuPart from './tenant-menu-part.vue';

const panel = usePanel();
const { overPage, collapsed } = useShellSidebar();
</script>

<template>
    <SidebarHeader>
        <SidebarMenu :class="cn(overPage && 'pe-8')">
            <SidebarMenuItem>
                <SidebarMenuButton size="lg">
                    <template #render="{ props, children }">
                        <PanelLink :href="panel.homeUrl ?? (panel.path || '/')" prefetch v-bind="props">
                            <component :is="children" />
                        </PanelLink>
                    </template>
                    <img
                        v-if="collapsed && panel.brandLogoCollapsed"
                        :src="panel.brandLogoCollapsed"
                        :alt="panel.brandName"
                        class="size-8 object-contain"
                    />
                    <BrandLogo
                        v-else-if="panel.brandLogo && !collapsed"
                        :panel="panel"
                        class="max-w-full object-contain object-left rtl:object-right"
                    />
                    <template v-else>
                        <BrandMonogram :panel="panel" class="bg-sidebar-accent-foreground text-sidebar-accent" />
                        <span class="truncate font-semibold">{{ panel.brandName }}</span>
                    </template>
                </SidebarMenuButton>
            </SidebarMenuItem>
        </SidebarMenu>
        <EnvironmentBadge v-if="overPage && !panel.withoutTopbar" class="px-2 sm:hidden" />
        <TenantMenuPart v-if="panel.tenant?.menu" placement="sidebar" />
    </SidebarHeader>
    <!-- What scrolls under the brand and the tenant menu fades, and the focus lands below the fade. The
         rail scrolls nothing, where Chromium would keep the fade of the list as it was. -->
    <SidebarContent
        class="scroll-pt-10 scroll-pb-1 supports-[animation-timeline:scroll()]:scroll-fade-t group-data-[collapsible=icon]:animate-none"
    >
        <RenderHook hook="sidebarNavStart" />
        <NavMain />
        <RenderHook hook="sidebarNavEnd" />
    </SidebarContent>
    <SidebarFooter class="empty:hidden">
        <DatabaseNotificationsTrigger placement="sidebar" />
        <RenderHook hook="userMenuBefore" />
        <NavUser placement="sidebar" />
        <RenderHook hook="userMenuAfter" />
    </SidebarFooter>
</template>
