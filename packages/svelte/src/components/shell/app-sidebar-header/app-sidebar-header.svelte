<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Only a panel with its navigation in the topbar draws it, and only from the sidebar's breakpoint up.
    const TopNavigation = lazyPart(
        () => import('@/components/shell/top-navigation/top-navigation.svelte'),
        'TopNavigation',
    );
</script>

<script lang="ts">
    import type { BreadcrumbItem as Crumb, NavigationPlace, SubNavigationItem } from '@halogenhq/core';
    import { AssistantButton } from '@/components/assistant/assistant-button';
    import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
    import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
    import { EnvironmentBadge } from '@/components/environment-indicator';
    import PanelLink from '@/components/panel-link.svelte';
    import { RenderHook } from '@/components/render-hook';
    import { SidebarToggle, TenantMenuPart } from '@/components/shell/app-sidebar';
    import { NavUser } from '@/components/shell/nav-user';
    import Suspense from '@/components/suspense.svelte';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import PageBreadcrumbs from './page-breadcrumbs.svelte';
    import SearchField from './search-field.svelte';
    import ToggleDivider from './toggle-divider.svelte';

    // The sticky bar above a page (U9). Below the sidebar's breakpoint, a panel with its navigation in the topbar keeps
    // the toggle of the sidebar that opens over the page, which then holds the tenant menu.
    let {
        title,
        breadcrumbs,
        tabs,
        place,
        isHeadingPast,
        onSearch,
    }: {
        title: string;
        breadcrumbs: Crumb[];
        tabs: SubNavigationItem[] | undefined;
        place: NavigationPlace;
        isHeadingPast: boolean;
        onSearch: () => void;
    } = $props();
    const context = usePanel();
    const panel = $derived(context.current);
    const shell = useShellSidebar();
    const isSidebarHidden = $derived(shell.overPage || (shell.collapsed && panel.sidebar?.collapsible === 'offcanvas'));
</script>

<header
    data-halogen-topbar=""
    class="sticky top-0 z-20 flex h-(--header-height) shrink-0 items-center gap-2 border-b bg-background px-4 sm:px-6 pointer-coarse:gap-4"
>
    <RenderHook hook="topbarStart" />
    {#if shell.hasToggle}
        <SidebarToggle class="-ms-1.5" />
        {#if place !== 'sidebar'}<ToggleDivider />{/if}
    {/if}
    {#if place !== 'sidebar'}
        <PanelLink href={panel.homeUrl ?? (panel.path || '/')} prefetch class="me-2 flex shrink-0 items-center gap-2">
            {#if panel.brandLogo}
                <BrandLogo {panel} class="object-contain object-left" />
            {:else}
                <BrandMonogram {panel} />
                <span class="truncate font-semibold">{panel.brandName}</span>
            {/if}
        </PanelLink>
        {#if panel.tenant?.menu && !(place === 'topbar' && shell.overPage)}<TenantMenuPart placement="topbar" />{/if}
    {/if}
    {#if place !== 'topbar'}
        <PageBreadcrumbs
            {title}
            {breadcrumbs}
            {tabs}
            afterToggle={shell.hasToggle}
            withTitle={isHeadingPast && isSidebarHidden}
        />
    {:else if !shell.overPage}
        <Suspense><TopNavigation /></Suspense>
    {/if}
    <!-- On a coarse pointer the gaps keep the hit areas of the bar's 28 px buttons from overlapping. -->
    <div
        class="ms-auto flex shrink-0 items-center gap-2 pointer-coarse:gap-4 max-md:has-data-[slot=render-hook]:min-w-0 max-md:has-data-[slot=render-hook]:shrink"
    >
        <!-- A phone's bar keeps its room for the page's name: the sidebar over the page shows the badge. -->
        <EnvironmentBadge chip="max-sm:hidden" class="max-sm:absolute" />
        <RenderHook hook="globalSearchBefore" />
        <SearchField onOpen={onSearch} />
        <RenderHook hook="globalSearchAfter" />
        <AssistantButton />
        <DatabaseNotificationsTrigger placement="topbar" />
        <NavUser placement="topbar" />
        <RenderHook hook="topbarEnd" />
    </div>
</header>
