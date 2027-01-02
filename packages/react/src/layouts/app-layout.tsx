import {
    pageWidth,
    navigationItems,
    navigationPlace,
    pathOf,
    recordCrumb,
    watchSlowVisits,
    type BreadcrumbItem,
    type SubNavigationItem,
    followOpening,
    paletteKeys,
} from '@halogenhq/core';
import { Head, usePage } from '@inertiajs/react';
import { prepareAnnouncements } from '@ui-sdk/core';
import {
    memo,
    useCallback,
    useEffect,
    useRef,
    useState,
    type ComponentProps,
    type CSSProperties,
    type ReactNode,
} from 'react';
import { Suspense } from '@/components/suspense';
import { ErrorBoundary, PartFailed } from '@/components/error-boundary';
import { PageFailed } from '@/components/page-failed';
import { AppSidebar, SidebarToggle } from '@/components/shell/app-sidebar';
import { AppSidebarHeader, PageBreadcrumbs } from '@/components/shell/app-sidebar-header';
import { CommandPalette } from '@/components/shell/command-palette';
import { ShellSidebarProvider } from '@/components/shell/shell-sidebar-provider';
import { EnvironmentBadge, EnvironmentLine } from '@/components/environment-indicator';
import { ActionFile } from '@/components/files/action-file';
import { RevealedValues } from '@/components/actions/revealed-values';
import { ImpersonationBanner } from '@/components/impersonation-banner';
import { NetworkStatus } from '@/components/network-status';
import { QueuedRuns } from '@/components/queued-runs';
import { AssistantOwner } from '@/components/assistant/assistant-button';
import {
    PageActionsBar,
    PageActionsRegion,
    PageDockProvider,
    PageHeader,
    useIsDocked,
} from '@/components/patterns/page-header';
import { SidePanelDock, SidePanelProvider } from '@/components/patterns/side-panel';
import { RenderHook, useRenderHook } from '@/components/render-hook';
import { SidebarInset } from '@/components/ui/sidebar';
import { Skeleton } from '@/components/ui/skeleton';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useIsHydrated } from '@/hooks/use-hydrated';
import { useKeptList } from '@/hooks/use-kept-list';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useRecentRecordTracking } from '@/hooks/use-recent-records';
import { useRouteFocus } from '@/hooks/use-route-focus';
import { useScrolledPast } from '@/hooks/use-scrolled-past';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport, loadParts } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';
import { PanelProvider, usePanel } from '@/lib/panel-context';
import type { LayoutProps } from '@/types';

const ShortcutSheet = lazyExport(chunks.shortcutSheet, 'ShortcutSheet');

// Field ids are column names, so the skip link's target is prefixed.
const CONTENT_ID = 'halogen-content';

type Props = LayoutProps & { children: ReactNode };

export default function AppLayout(props: Props) {
    return (
        <PanelProvider>
            <PageDockProvider>
                <Shell {...props} />
            </PageDockProvider>
        </PanelProvider>
    );
}

// The sidebar stays mounted across visits, and the focus lands on the page's heading after one. Every flex column down
// to the content is `min-w-0`, so a wide table scrolls in its own box rather than widening the page. Each response
// renders the shell with its page, so the parts around the page are memoized, on what each shows.
function Shell({
    title,
    heading: headingText,
    description,
    breadcrumbs = [],
    actions,
    docksActions = false,
    headerFilters,
    maxContentWidth,
    formWidth,
    isWide,
    children,
}: Props) {
    const page = usePage();
    const panel = usePanel();
    const t = useTranslator();
    const pageTitle = `${title} · ${panel.brandName}`;
    const pageKey = `${page.component} ${page.url}`;
    const place = navigationPlace(panel);
    const keptList = useKeptList();
    const crumbs = breadcrumbs.length
        ? breadcrumbs.map((crumb) => (crumb.href ? { ...crumb, href: keptList(crumb.href) } : crumb))
        : [{ title }];
    const { subNavigation: tabs } = page.props as { subNavigation?: SubNavigationItem[] };
    // Named above the heading below `sm`, where no breadcrumbs name it.
    const record = panel.withoutBreadcrumbs ? undefined : recordCrumb(crumbs, tabs);
    const width = maxContentWidth ?? panel.maxContentWidth;
    const heading = useRef<HTMLElement | null>(null);
    const [isHeadingPast, watchHeading] = useScrolledPast();
    const headingRef = useCallback(
        (node: HTMLElement | null) => {
            if (!node) return;
            heading.current = node;
            const stop = watchHeading(node);
            return () => {
                heading.current = null;
                stop?.();
            };
        },
        [watchHeading],
    );
    const [isPaletteOpen, setPaletteOpen] = useState(false);
    const [sheet, setSheet] = useState({ open: false, loaded: false });
    const openSheet = useCallback((open: boolean) => setSheet({ open, loaded: true }), []);
    // A boundary that suspends even for code that is there reveals it 300 ms later, so `loadParts` keeps it.
    useEffect(() => void loadParts((name) => name === 'ShortcutSheet').catch(() => {}), []);
    const openPalette = useCallback(() => setPaletteOpen(true), [setPaletteOpen]);
    const actionsBefore = useRenderHook('pageHeaderActionsBefore');
    const actionsAfter = useRenderHook('pageHeaderActionsAfter');
    const slowUrl = useSlowVisit();
    const slowVisit = slowUrl !== undefined;
    useRouteFocus(heading, pageTitle, slowVisit);
    useRecentRecordTracking();
    // A panel that broadcasts connects once its first page has painted, and its live props refresh from then on.
    const { broadcasting } = panel;
    useEffect(() => {
        if (broadcasting)
            followOpening(import('@/lib/realtime').then(({ realtime }) => realtime.connect(broadcasting)));
    }, [broadcasting]);
    // UI SDK's live regions, which `announce` and the toasts write to, exist before the first announcement, as some
    // screen readers need.
    useEffect(() => prepareAnnouncements(document), []);

    const guarded = (part: ReactNode) =>
        part && (
            <ErrorBoundary resetKey={pageKey} fallback={(retry) => <PartFailed retry={retry} />}>
                {part}
            </ErrorBoundary>
        );
    const guardedActions = guarded(actions);
    const pageActions =
        actionsBefore.length || actionsAfter.length ? (
            <>
                <RenderHook hook="pageHeaderActionsBefore" />
                {guardedActions}
                <RenderHook hook="pageHeaderActionsAfter" />
            </>
        ) : (
            guardedActions
        );
    const isPhone = useIsBelow('sm');
    const isDocked = useIsDocked();
    // The bar has no actions until the header can take them back, or it would hand them over without end.
    const isActionsBarShown = isPhone && !isDocked && (docksActions || isHeadingPast) && Boolean(pageActions);
    const header = (
        <PageHeader
            data-halogen-page-header=""
            breadcrumbs={
                (panel.withoutTopbar || place === 'topbar') && (
                    <ContentBreadcrumbs title={title} breadcrumbs={crumbs} tabs={tabs} />
                )
            }
            title={headingText ?? title}
            description={description}
            // The room of those that move to the bar as the page scrolls stays, so that the page doesn't move.
            actions={
                !isActionsBarShown ? pageActions : docksActions ? null : <div className="h-9 pointer-coarse:h-11" />
            }
            filters={guarded(headerFilters)}
            beforeHeading={
                <>
                    {record && !title.includes(record.title) && (
                        <p className="line-clamp-2 text-sm wrap-break-word text-muted-foreground sm:hidden print:block">
                            {record.title}
                        </p>
                    )}
                    <RenderHook hook="pageHeaderHeadingBefore" />
                </>
            }
            afterHeading={<RenderHook hook="pageHeaderHeadingAfter" />}
            headingProps={{ id: CONTENT_ID, ref: headingRef, tabIndex: -1 }}
        />
    );
    return (
        <SidePanelProvider>
            <ShellSidebarProvider
                data-halogen-layout=""
                data-halogen-density={panel.density}
                data-without-topbar={panel.withoutTopbar ? '' : undefined}
                // An `undefined` would drop the registry's own widths.
                style={
                    {
                        ...(panel.sidebar?.width && { '--sidebar-width': panel.sidebar.width }),
                        ...(panel.sidebar?.collapsedWidth && { '--sidebar-width-icon': panel.sidebar.collapsedWidth }),
                    } as CSSProperties
                }
            >
                <Head title={pageTitle} />
                <RenderHook hook="headEnd" />
                <a
                    href={`#${CONTENT_ID}`}
                    onClick={(event) => {
                        // Focused directly, so that the URL keeps no hash.
                        event.preventDefault();
                        heading.current?.focus();
                    }}
                    className="sr-only focus:not-sr-only focus:fixed focus:start-2 focus:top-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:shadow-md focus:ring-2 focus:ring-ring"
                >
                    {t('layout.skip_to_content')}
                </a>
                {place === 'sidebar' ? <AppSidebar /> : place === 'topbar' && <MobileSidebar />}
                {/* The frame's corners cut the top bar and the action bar, which stick to the window. */}
                <SidebarInset className="sticky-action-bar-frame min-w-0 md:peer-data-[variant=inset]:overflow-clip">
                    {!panel.withoutTopbar && (
                        <AppSidebarHeader
                            title={title}
                            breadcrumbs={crumbs}
                            tabs={tabs}
                            place={place}
                            isHeadingPast={isHeadingPast}
                            onSearch={openPalette}
                        />
                    )}
                    <ImpersonationBanner />
                    <NetworkStatus />
                    <QueuedRuns />
                    <ActionFile />
                    <RevealedValues />
                    <SidePanelDock>
                        <PageContent
                            className={cn(
                                '@container mx-auto flex w-full min-w-0 flex-1 flex-col gap-3 px-3 py-4 sm:gap-5 sm:p-6',
                                pageActions && 'max-sm:not-has-[[data-sticky-action-bar]]:pb-20',
                                pageWidth(width, formWidth, isWide),
                                slowVisit && 'relative',
                            )}
                            aria-busy={slowVisit || undefined}
                        >
                            {slowUrl !== undefined && <PageSkeleton url={slowUrl} />}
                            {/* It keeps its height, and with it the scroll that Inertia saves for Back. */}
                            <div className={cn('contents', slowVisit && 'invisible **:transition-none')}>
                                <RenderHook hook="contentBefore" />
                                {header}
                                <ErrorBoundary resetKey={pageKey} fallback={(retry) => <PageFailed retry={retry} />}>
                                    {children}
                                </ErrorBoundary>
                                <RenderHook hook="contentAfter" />
                            </div>
                        </PageContent>
                    </SidePanelDock>
                    {isActionsBarShown && <PageActionsBar isDock={docksActions}>{pageActions}</PageActionsBar>}
                    <PageActionsRegion />
                </SidebarInset>
                <EnvironmentLine />
                <KeyboardShortcuts openPalette={openPalette} openSheet={openSheet} />
                <AssistantOwner />
                {/* In the layout's own code: a letter typed after the shortcut has no field until the palette draws. */}
                <CommandPalette
                    open={isPaletteOpen}
                    onOpenChange={setPaletteOpen}
                    onShowShortcuts={() => openSheet(true)}
                />
                {sheet.loaded && (
                    <Suspense>
                        <ShortcutSheet open={sheet.open} onOpenChange={openSheet} />
                    </Suspense>
                )}
            </ShellSidebarProvider>
            <RenderHook hook="bodyEnd" />
        </SidePanelProvider>
    );
}

// A page that the server rendered takes no input until the browser has hydrated it, which would lose what the user
// typed, and send a form's fields in the URL. The navigation's links work from the start.
function PageContent(props: ComponentProps<'div'>) {
    return <div {...props} inert={!useIsHydrated()} />;
}

function useSlowVisit() {
    const [url, setUrl] = useState<string>();
    useEffect(() => watchSlowVisits(setUrl), []);
    return url;
}

// It lies over the page that the visit leaves and stays in view, however far down that page is scrolled. A page of the
// navigation has its title before it lands, from its item's label.
function PageSkeleton({ url }: { url: string }) {
    const t = useTranslator();
    const { path, homeUrl, homeLabel, navigation = [] } = usePanel();
    const pathname = (address: string) => pathOf(address).split('?')[0];
    const target = pathname(url);
    const title =
        !homeUrl && target === (path || '/')
            ? (homeLabel ?? t('pages.dashboard.title'))
            : navigationItems(navigation).find((item) => pathname(item.url) === target)?.label;
    return (
        <div className="absolute inset-0 px-3 py-4 sm:p-6">
            <div className="sticky top-[calc(var(--header-height)+--spacing(4))] flex flex-col gap-3 sm:top-[calc(var(--header-height)+--spacing(6))] sm:gap-5">
                {title && <h1 className="text-[1.75rem]/8.5 font-semibold tracking-tight sm:text-3xl">{title}</h1>}
                <div role="status" className="flex flex-col gap-6">
                    <span className="sr-only">{t('controls.pending')}</span>
                    {!title && <Skeleton aria-hidden className="h-8 w-48" />}
                    <Skeleton aria-hidden className="h-8 w-full max-w-96" />
                    <Skeleton aria-hidden className="h-80 w-full" />
                </div>
            </div>
        </div>
    );
}

// With the navigation in the topbar, the sidebar opens over the page below its breakpoint alone.
function MobileSidebar() {
    const { overPage } = useShellSidebar();
    return overPage ? <AppSidebar /> : null;
}

function ContentBreadcrumbs({
    title,
    breadcrumbs,
    tabs,
}: {
    title: string;
    breadcrumbs: BreadcrumbItem[];
    tabs: SubNavigationItem[] | undefined;
}) {
    const panel = usePanel();
    const { hasToggle } = useShellSidebar();

    return (
        <div className="flex min-h-8 min-w-0 items-center gap-2 empty:hidden">
            {panel.withoutTopbar && hasToggle && <SidebarToggle />}
            <PageBreadcrumbs title={title} breadcrumbs={breadcrumbs} tabs={tabs} />
            {panel.withoutTopbar && <EnvironmentBadge className="ms-auto" />}
        </div>
    );
}

// A component of its own, so that the shortcuts that the page's rows declare as they mount don't render the layout
// again.
const KeyboardShortcuts = memo(function KeyboardShortcuts({
    openPalette,
    openSheet,
}: {
    openPalette: () => void;
    openSheet: (open: boolean) => void;
}) {
    const t = useTranslator();
    const panel = usePanel();
    useKeyBindings([
        {
            id: 'halogen:command-palette',
            label: t('shortcuts.open_palette'),
            keys: paletteKeys(panel),
            isPanel: true,
            run: openPalette,
        },
        {
            id: 'halogen:shortcuts',
            label: t('shortcuts.open_sheet'),
            keys: '?',
            isPanel: true,
            run: () => openSheet(true),
        },
    ]);
    return null;
});
