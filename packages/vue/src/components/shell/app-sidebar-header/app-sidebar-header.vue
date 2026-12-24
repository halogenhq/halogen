<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// Only a panel with its navigation in the topbar draws it, and only from the sidebar's breakpoint up.
const TopNavigation = lazyPart(() => import('@/components/shell/top-navigation/top-navigation.vue'));
</script>

<script setup lang="ts">
import type { BreadcrumbItem as Crumb, NavigationPlace, SubNavigationItem } from '@halogenhq/core';
import { computed } from 'vue';
import { AssistantButton } from '@/components/assistant/assistant-button';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { EnvironmentBadge } from '@/components/environment-indicator';
import PanelLink from '@/components/panel-link.vue';
import { RenderHook } from '@/components/render-hook';
import { SidebarToggle, TenantMenuPart } from '@/components/shell/app-sidebar';
import { NavUser } from '@/components/shell/nav-user';
import PartSuspense from '@/components/suspense.vue';
import { usePanel } from '@/lib/panel-context';
import { useShellSidebar } from '@/lib/use-shell-sidebar';
import PageBreadcrumbs from './page-breadcrumbs.vue';
import SearchField from './search-field.vue';
import ToggleDivider from './toggle-divider.vue';

// The sticky bar above a page (U9). Below the sidebar's breakpoint, a panel with its navigation in the topbar keeps the
// toggle of the sidebar that opens over the page, which then holds the tenant menu.
const { title, breadcrumbs, tabs, place, isHeadingPast } = defineProps<{
    title: string;
    breadcrumbs: Crumb[];
    tabs?: SubNavigationItem[];
    place: NavigationPlace;
    isHeadingPast: boolean;
}>();
const emit = defineEmits<{ search: [] }>();
const panel = usePanel();
const { overPage, collapsed, hasToggle } = useShellSidebar();
const isSidebarHidden = computed(
    () => overPage.value || (collapsed.value && panel.value.sidebar?.collapsible === 'offcanvas'),
);
</script>

<template>
    <header
        data-halogen-topbar=""
        class="sticky top-0 z-20 flex h-(--header-height) shrink-0 items-center gap-2 border-b bg-background px-4 sm:px-6 pointer-coarse:gap-4"
    >
        <RenderHook hook="topbarStart" />
        <SidebarToggle v-if="hasToggle" class="-ms-1.5" />
        <template v-if="place !== 'sidebar'">
            <ToggleDivider v-if="hasToggle" />
            <PanelLink
                :href="panel.homeUrl ?? (panel.path || '/')"
                prefetch
                class="me-2 flex shrink-0 items-center gap-2"
            >
                <BrandLogo v-if="panel.brandLogo" :panel="panel" class="object-contain object-left" />
                <template v-else>
                    <BrandMonogram :panel="panel" />
                    <span class="truncate font-semibold">{{ panel.brandName }}</span>
                </template>
            </PanelLink>
            <TenantMenuPart v-if="panel.tenant?.menu && !(place === 'topbar' && overPage)" placement="topbar" />
        </template>
        <PartSuspense v-if="place === 'topbar' && !overPage"><TopNavigation /></PartSuspense>
        <PageBreadcrumbs
            v-if="place !== 'topbar'"
            :title="title"
            :breadcrumbs="breadcrumbs"
            :tabs="tabs"
            :after-toggle="hasToggle"
            :with-title="isHeadingPast && isSidebarHidden"
        />
        <!-- On a coarse pointer the gaps keep the hit areas of the bar's 28 px buttons from overlapping. -->
        <div
            class="ms-auto flex shrink-0 items-center gap-2 pointer-coarse:gap-4 max-md:has-data-[slot=render-hook]:min-w-0 max-md:has-data-[slot=render-hook]:shrink"
        >
            <!-- A phone's bar keeps its room for the page's name: the sidebar over the page shows the badge. -->
            <EnvironmentBadge chip="max-sm:hidden" class="max-sm:absolute" />
            <RenderHook hook="globalSearchBefore" />
            <SearchField @click="emit('search')" />
            <RenderHook hook="globalSearchAfter" />
            <AssistantButton />
            <DatabaseNotificationsTrigger placement="topbar" />
            <NavUser placement="topbar" />
            <RenderHook hook="topbarEnd" />
        </div>
    </header>
</template>
