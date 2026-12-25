<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // Loaded when first opened, since a page shows neither until the user asks for it.
    const CommandPalette = lazyPart(
        () => import('@/components/shell/command-palette/command-palette.svelte'),
        'CommandPalette',
    );
    const ShortcutSheet = lazyPart(
        () => import('@/components/shell/shortcut-sheet/shortcut-sheet.svelte'),
        'ShortcutSheet',
    );

    // Field ids are column names, so the skip link's target is prefixed.
    const CONTENT_ID = 'halogen-content';
</script>

<script lang="ts">
    import {
        hasLoadedProp,
        pageWidth,
        navigationPlace,
        watchSlowVisits,
        type SubNavigationItem,
    } from '@halogenhq/core';
    import { usePage } from '@inertiajs/svelte';
    import { prepareAnnouncements } from '@ui-sdk/core';
    import { onMount, untrack, type Snippet } from 'svelte';
    import { createAttachmentKey } from 'svelte/attachments';
    import { ActionProgress } from '@/components/action-progress';
    import { AssistantOwner } from '@/components/assistant/assistant-button';
    import { EnvironmentLine } from '@/components/environment-indicator';
    import ErrorBoundary from '@/components/error-boundary.svelte';
    import ImpersonationBanner from '@/components/impersonation-banner.svelte';
    import NetworkStatus from '@/components/network-status.svelte';
    import PageFailed from '@/components/page-failed.svelte';
    import { PageActionsBar, PageActionsRegion, useIsDocked } from '@/components/patterns/page-header';
    import { SidePanelDock, SidePanelProvider } from '@/components/patterns/side-panel';
    import { needsHeadingProps, RenderHook, renderHooksOn, useRenderHook } from '@/components/render-hook';
    import { AppSidebar } from '@/components/shell/app-sidebar';
    import { AppSidebarHeader, paletteKeys } from '@/components/shell/app-sidebar-header';
    import ShellSidebarProvider from '@/components/shell/shell-sidebar-provider.svelte';
    import Suspense from '@/components/suspense.svelte';
    import { SidebarInset } from '@/components/ui/sidebar';
    import { Skeleton } from '@/components/ui/skeleton';
    import WhenShown from '@/components/when-shown.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { styleOf } from '@/lib/style';
    import { useIsBelow } from '@/lib/use-breakpoint.svelte';
    import { useIsHydrated } from '@/lib/use-hydrated.svelte';
    import { useKeptList } from '@/lib/use-kept-list.svelte';
    import { useKeyBindings } from '@/lib/use-key-bindings.svelte';
    import { useRecentRecordTracking } from '@/lib/use-recent-records.svelte';
    import { useRouteFocus } from '@/lib/use-route-focus.svelte';
    import { useScrolledPast } from '@/lib/use-scrolled-past.svelte';
    import type { LayoutProps } from '@/types';
    import MobileSidebar from './mobile-sidebar.svelte';
    import PageActions from './page-actions.svelte';
    import PageSkeleton from './page-skeleton.svelte';
    import PageTitle from './page-title.svelte';

    // The sidebar stays mounted across visits, and the focus lands on the page's heading after one. Every flex column
    // down to the content is `min-w-0`, so a wide table scrolls in its own box rather than widening the page.
    let {
        title,
        heading: headingText,
        description,
        breadcrumbs = [],
        actions,
        docksActions = false,
        headerFilters,
        maxContentWidth,
        formWidth,
        children,
    }: LayoutProps & { children: Snippet } = $props();

    const page = usePage<{ subNavigation?: SubNavigationItem[] }>();
    const context = usePanel();
    const panel = $derived(context.current);
    const t = useTranslator();
    const pageTitle = $derived(`${title} · ${panel.brandName}`);
    const pageKey = $derived(`${page.component} ${page.url}`);
    const place = $derived(navigationPlace(panel));
    const keptList = useKeptList();
    const crumbs = $derived(
        breadcrumbs.length > 0
            ? breadcrumbs.map((crumb) => (crumb.href ? { ...crumb, href: keptList(crumb.href) } : crumb))
            : [{ title }],
    );
    const tabs = $derived(page.props.subNavigation);
    const width = $derived(maxContentWidth ?? panel.maxContentWidth);

    let heading = $state.raw<HTMLElement | null>(null);
    // The heading takes the focus of its placeholder if the user left it there. The placeholder leaves the page with its
    // focus before anything of it runs, so this reads the focus before each response draws.
    let isFocused = false;
    $effect.pre(() => {
        void page.props;
        isFocused = untrack(() => heading !== null && heading === document.activeElement);
    });
    function holdHeading(element: HTMLElement) {
        heading = element;
        if (isFocused) element.focus({ preventScroll: true });
        return () => {
            if (heading === element) heading = null;
        };
    }
    const headingProps = { id: CONTENT_ID, tabindex: -1, [createAttachmentKey()]: holdHeading };
    const isHeadingPast = useScrolledPast(() => heading);
    const headingWaits = $derived(
        renderHooksOn(page).some(needsHeadingProps) && !hasLoadedProp(page, 'renderHookProps'),
    );

    const palette = $state({ open: false, loaded: false });
    const sheet = $state({ open: false, loaded: false });
    const openPalette = () => void Object.assign(palette, { open: true, loaded: true });
    const openSheet = () => void Object.assign(sheet, { open: true, loaded: true });
    useKeyBindings(() => [
        {
            id: 'halogen:command-palette',
            label: t('shortcuts.open_palette'),
            keys: paletteKeys(panel),
            isPanel: true,
            run: openPalette,
        },
        { id: 'halogen:shortcuts', label: t('shortcuts.open_sheet'), keys: '?', isPanel: true, run: openSheet },
    ]);

    let slowUrl = $state<string>();
    onMount(() => watchSlowVisits((url) => (slowUrl = url)));
    const slowVisit = $derived(slowUrl !== undefined);
    useRouteFocus(
        () => heading,
        () => pageTitle,
        () => slowVisit,
    );
    useRecentRecordTracking();

    // A panel that broadcasts connects once its first page has painted, and its live props refresh from then on.
    $effect(() => {
        const { broadcasting } = panel;
        if (broadcasting) void import('@/lib/realtime').then(({ realtime }) => realtime.connect(broadcasting));
    });
    // UI SDK's live regions, which `announce` and the toasts write to, exist before the first announcement, as some
    // screen readers need.
    onMount(() => void prepareAnnouncements(document));

    const actionsBefore = useRenderHook(() => 'pageHeaderActionsBefore');
    const actionsAfter = useRenderHook(() => 'pageHeaderActionsAfter');
    const hasActions = $derived(!!actions || actionsBefore.current.length > 0 || actionsAfter.current.length > 0);
    const isPhone = useIsBelow(() => 'sm');
    const docked = useIsDocked();
    // The bar has no actions until the header can take them back, or it would hand them over without end.
    const isActionsBarShown = $derived(
        isPhone.current && !headingWaits && !docked.current && (docksActions || isHeadingPast.current) && hasActions,
    );
    const actionsPlace = $derived.by(() => {
        if (!hasActions) return 'none' as const;
        if (!isActionsBarShown) return 'header' as const;
        return docksActions ? ('dock' as const) : ('bar' as const);
    });

    // A page that the server rendered takes no input until the browser has hydrated it, which would lose what the user
    // typed, and send a form's fields in the URL. The navigation's links work from the start.
    const hydrated = useIsHydrated();

    const widths = $derived(
        styleOf({
            ...(panel.sidebar?.width && { '--sidebar-width': panel.sidebar.width }),
            ...(panel.sidebar?.collapsedWidth && { '--sidebar-width-icon': panel.sidebar.collapsedWidth }),
        }),
    );

    // Focused directly, so that the URL keeps no hash.
    function skip(event: MouseEvent) {
        event.preventDefault();
        heading?.focus();
    }
</script>

{#snippet header()}
    <PageTitle
        {title}
        heading={headingText}
        {description}
        breadcrumbs={crumbs}
        {tabs}
        {actions}
        filters={headerFilters}
        place={actionsPlace}
        resetKey={pageKey}
        {headingProps}
        hasBreadcrumbs={!!panel.withoutTopbar || place === 'topbar'}
    />
{/snippet}

<svelte:head><title>{pageTitle}</title></svelte:head>

<SidePanelProvider>
    <ShellSidebarProvider
        data-halogen-layout=""
        data-halogen-density={panel.density}
        data-without-topbar={panel.withoutTopbar ? '' : undefined}
        style={widths}
    >
        <RenderHook hook="headEnd" />
        <a
            href={`#${CONTENT_ID}`}
            onclick={skip}
            class="sr-only focus:not-sr-only focus:fixed focus:start-2 focus:top-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:shadow-md focus:ring-2 focus:ring-ring"
        >
            {t('layout.skip_to_content')}
        </a>
        {#if place === 'sidebar'}<AppSidebar />{:else if place === 'topbar'}<MobileSidebar />{/if}
        <!-- The frame's corners cut the top bar and the action bar, which stick to the window. -->
        <SidebarInset class="sticky-action-bar-frame min-w-0 md:peer-data-[variant=inset]:overflow-clip">
            {#if !panel.withoutTopbar}
                <AppSidebarHeader
                    {title}
                    breadcrumbs={crumbs}
                    {tabs}
                    {place}
                    isHeadingPast={isHeadingPast.current}
                    onSearch={openPalette}
                />
            {/if}
            <ImpersonationBanner />
            <NetworkStatus />
            <ActionProgress />
            <SidePanelDock>
                <div
                    class={cn(
                        '@container mx-auto flex w-full min-w-0 flex-1 flex-col gap-3 px-3 py-4 sm:gap-5 sm:p-6',
                        hasActions && 'max-sm:not-has-[[data-sticky-action-bar]]:pb-20',
                        pageWidth(width, formWidth),
                    )}
                    aria-busy={slowVisit || undefined}
                    inert={!hydrated.current}
                >
                    {#if slowUrl !== undefined}<PageSkeleton url={slowUrl} />{/if}
                    <div hidden={slowVisit} class="contents">
                        <RenderHook hook="contentBefore" />
                        {#if headingWaits}
                            <WhenShown prop="renderHookProps" eager children={header}>
                                {#snippet fallback()}
                                    <Skeleton {...headingProps} aria-busy="true" class="h-20 w-full" />
                                {/snippet}
                            </WhenShown>
                        {:else}
                            {@render header()}
                        {/if}
                        <ErrorBoundary resetKey={pageKey} {children}>
                            {#snippet fallback(retry)}<PageFailed {retry} />{/snippet}
                        </ErrorBoundary>
                        <RenderHook hook="contentAfter" />
                    </div>
                </div>
            </SidePanelDock>
            {#if isActionsBarShown}
                <PageActionsBar isDock={docksActions}><PageActions {actions} resetKey={pageKey} /></PageActionsBar>
            {/if}
            <PageActionsRegion />
        </SidebarInset>
        <EnvironmentLine />
        <AssistantOwner />
        {#if palette.loaded}
            <Suspense><CommandPalette bind:open={palette.open} onShowShortcuts={openSheet} /></Suspense>
        {/if}
        {#if sheet.loaded}<Suspense><ShortcutSheet bind:open={sheet.open} /></Suspense>{/if}
    </ShellSidebarProvider>
    <RenderHook hook="bodyEnd" />
</SidePanelProvider>
