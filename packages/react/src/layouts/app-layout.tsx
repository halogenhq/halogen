import { MAX_WIDTHS, navigationPlace, watchSlowVisits, type BreadcrumbItem } from '@halogenhq/core';
import { Head, usePage } from '@inertiajs/react';
import { prepareAnnouncements } from '@ui-sdk/core';
import { lazy, useCallback, useEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { ActionProgress } from '@/components/action-progress';
import { AppSidebar, SidebarToggle } from '@/components/app-sidebar';
import { AppSidebarHeader, PageBreadcrumbs, paletteKeys } from '@/components/app-sidebar-header';
import { ImpersonationBanner } from '@/components/impersonation-banner';
import { NetworkStatus } from '@/components/network-status';
import { PageHeader } from '@/components/patterns/page-header';
import { needsHeadingProps, RenderHook, renderHooksOn, useRenderHook } from '@/components/render-hook';
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { Skeleton } from '@/components/ui/skeleton';
import { WhenShown } from '@/components/when-shown';
import { useKeyBindings } from '@/hooks/use-key-bindings';
import { useRecentRecordTracking } from '@/hooks/use-recent-records';
import { useRouteFocus } from '@/hooks/use-route-focus';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

// Loaded when first opened, since a page shows neither until the user asks for it.
const CommandPalette = lazy(() =>
    import('@/components/command-palette').then((module) => ({ default: module.CommandPalette })),
);
const ShortcutSheet = lazy(() =>
    import('@/components/shortcut-sheet').then((module) => ({ default: module.ShortcutSheet })),
);

/** The id of the page's content, which the skip link leads to. Field ids are column names, so it is prefixed. */
const CONTENT_ID = 'halogen-content';

/**
 * The persistent layout of the panel's pages: the sidebar stays mounted across visits. Each page passes its title, its
 * heading when it differs, the line under the heading, its breadcrumbs, header actions and its own content width
 * through its `layout` property, which the page header pattern draws. A skip link leads past the sidebar and the top
 * bar to the page's heading, where the focus also lands after a visit. The render hooks of the document and the
 * content render here, and those of the sidebar in `AppSidebar`.
 *
 * The panel places its navigation (`navigationPlace`): in the sidebar; in the topbar, with the sidebar opening over
 * the page below its breakpoint alone; or nowhere, without a sidebar. A panel without the topbar heads the content
 * with the breadcrumbs, after the sidebar's toggle. The sidebar opens or rests on its rail on the first paint as its
 * cookie says, which the server shares as `panel.sidebar.isCollapsed`.
 *
 * The root carries the panel's density (`data-halogen-density`), whose tokens size every control, row and gap below
 * it. The content is a container that keeps to the middle, no wider than the page's width or the panel's (the
 * `--content-width` token unless set), with the page's padding and the gap between its regions from the tokens, while
 * the top bar spans the window. Every flex column down to the content is `min-w-0`, so that a wide table scrolls in its
 * own box rather than widening the page.
 *
 * A visit to another page that the server hasn't answered after a moment swaps the page it leaves for a skeleton of a
 * page's header and content, which the content marks busy, until the next page lands.
 *
 * The layout listens for the page's keyboard shortcuts, which open the command palette and the sheet of shortcuts, as
 * the top bar's search field opens the palette too, and remembers the records that the user opens, which the palette
 * offers. Under the top bar, a banner shows while another user acts as the logged-in one, with "Stop impersonating"
 * (`ImpersonationBanner`), another while the browser is offline, and a visit that the network fails toasts with a Retry
 * button (`NetworkStatus`).
 */
export default function AppLayout({
    title,
    heading: headingText,
    description,
    breadcrumbs = [],
    actions,
    filters,
    maxContentWidth,
    children,
}: LayoutProps & { children: ReactNode }) {
    const page = usePage();
    const { panel } = page.props;
    const t = useTranslator();
    const pageTitle = `${title} · ${panel.brandName}`;
    const place = navigationPlace(panel);
    const crumbs = breadcrumbs.length ? breadcrumbs : [{ title }];
    const width = maxContentWidth ?? panel.maxContentWidth;
    const heading = useRef<HTMLElement | null>(null);
    // Transfer focus from the placeholder only if the user left it there.
    const focused = useRef(false);
    const headingRef = useCallback((node: HTMLElement | null) => {
        if (!node) focused.current = heading.current === document.activeElement;
        else if (focused.current) node.focus({ preventScroll: true });
        heading.current = node;
    }, []);
    const [palette, setPalette] = useState({ open: false, loaded: false });
    const [sheet, setSheet] = useState({ open: false, loaded: false });
    const openPalette = useCallback((open: boolean) => setPalette({ open, loaded: true }), []);
    const openSheet = useCallback((open: boolean) => setSheet({ open, loaded: true }), []);
    const actionsBefore = useRenderHook('pageHeaderActionsBefore');
    const actionsAfter = useRenderHook('pageHeaderActionsAfter');
    const slowVisit = useSlowVisit();
    useRouteFocus(heading, pageTitle, slowVisit);
    useRecentRecordTracking();
    // A panel that broadcasts connects once its first page has painted, and its live props refresh from then on.
    useEffect(() => {
        const { broadcasting } = panel;
        if (broadcasting) void import('@/lib/realtime').then(({ connectRealtime }) => connectRealtime(broadcasting));
    }, [panel.broadcasting]);
    // UI SDK's live regions, which `announce` and the toasts write to, exist before the first announcement, as some
    // screen readers need.
    useEffect(() => prepareAnnouncements(document), []);

    const header = (
        <PageHeader
            data-halogen-page-header=""
            breadcrumbs={
                (panel.withoutTopbar || place === 'topbar') && (
                    <ContentBreadcrumbs
                        title={title}
                        breadcrumbs={crumbs}
                        withToggle={!!panel.withoutTopbar && place !== 'none'}
                    />
                )
            }
            title={headingText ?? title}
            description={description}
            actions={
                actionsBefore.length || actionsAfter.length ? (
                    <>
                        <RenderHook hook="pageHeaderActionsBefore" />
                        {actions}
                        <RenderHook hook="pageHeaderActionsAfter" />
                    </>
                ) : (
                    actions
                )
            }
            filters={filters}
            beforeHeading={<RenderHook hook="pageHeaderHeadingBefore" />}
            afterHeading={<RenderHook hook="pageHeaderHeadingAfter" />}
            headingProps={{ id: CONTENT_ID, ref: headingRef, tabIndex: -1 }}
        />
    );
    return (
        <SidebarProvider
            data-halogen-layout=""
            data-halogen-density={panel.density}
            data-without-topbar={panel.withoutTopbar ? '' : undefined}
            defaultOpen={!panel.sidebar?.isCollapsed}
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
                className="sr-only focus:not-sr-only focus:fixed focus:start-2 focus:top-2 focus:z-toast focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:text-label focus:shadow-md focus:ring-2 focus:ring-ring"
            >
                {t('layout.skip_to_content')}
            </a>
            {place === 'sidebar' ? <AppSidebar /> : place === 'topbar' && <MobileSidebar />}
            {/* The page takes the room that the docked sidebar leaves, however wide its content would be. */}
            <SidebarInset className="min-w-0">
                {!panel.withoutTopbar && (
                    <AppSidebarHeader
                        title={title}
                        breadcrumbs={crumbs}
                        place={place}
                        onSearch={() => openPalette(true)}
                    />
                )}
                <ImpersonationBanner />
                <NetworkStatus />
                <ActionProgress />
                <div
                    className={cn(
                        '@container mx-auto flex w-full min-w-0 flex-1 flex-col gap-region p-page',
                        width ? MAX_WIDTHS[width] : 'max-w-content',
                    )}
                    aria-busy={slowVisit || undefined}
                >
                    {slowVisit && <PageSkeleton />}
                    <div hidden={slowVisit} className="contents">
                        <RenderHook hook="contentBefore" />
                        {renderHooksOn(page).some(needsHeadingProps) ? (
                            <WhenShown
                                prop="renderHookProps"
                                eager
                                fallback={
                                    <Skeleton
                                        id={CONTENT_ID}
                                        ref={headingRef}
                                        tabIndex={-1}
                                        aria-busy="true"
                                        className="h-20 w-full"
                                    />
                                }
                            >
                                {header}
                            </WhenShown>
                        ) : (
                            header
                        )}
                        {children}
                        <RenderHook hook="contentAfter" />
                    </div>
                </div>
            </SidebarInset>
            <KeyboardShortcuts openPalette={openPalette} openSheet={openSheet} />
            {palette.loaded && (
                <Suspense>
                    <CommandPalette
                        open={palette.open}
                        onOpenChange={openPalette}
                        onShowShortcuts={() => openSheet(true)}
                    />
                </Suspense>
            )}
            {sheet.loaded && (
                <Suspense>
                    <ShortcutSheet open={sheet.open} onOpenChange={openSheet} />
                </Suspense>
            )}
            <RenderHook hook="bodyEnd" />
        </SidebarProvider>
    );
}

/** Whether a visit to another page has run long enough that the layout shows a skeleton in the place of the page. */
function useSlowVisit() {
    const [slow, setSlow] = useState(false);
    useEffect(() => watchSlowVisits(setSlow), []);
    return slow;
}

/** The skeleton of a page's header and content, in the places of the first paint's shell, which names its wait. */
function PageSkeleton() {
    const t = useTranslator();
    return (
        <div role="status" className="flex flex-col gap-region">
            <span className="sr-only">{t('controls.pending')}</span>
            <Skeleton aria-hidden className="h-8 w-48 motion-reduce:animate-none" />
            <Skeleton aria-hidden className="h-8 w-full max-w-96 motion-reduce:animate-none" />
            <Skeleton aria-hidden className="h-80 w-full motion-reduce:animate-none" />
        </div>
    );
}

/** The sidebar of a panel with its navigation in the topbar, which opens over the page below its breakpoint alone. */
function MobileSidebar() {
    const { overPage } = useShellSidebar();
    return overPage ? <AppSidebar /> : null;
}

/**
 * The breadcrumbs at the head of the page's header, where the topbar holds the navigation or the panel has no topbar,
 * then after the toggle of the sidebar, which a sidebar that never collapses has only where it opens over the page, and
 * a panel without navigation, which has no sidebar, never has.
 */
function ContentBreadcrumbs({
    title,
    breadcrumbs,
    withToggle,
}: {
    title: string;
    breadcrumbs: BreadcrumbItem[];
    withToggle: boolean;
}) {
    const { panel } = usePage().props;
    const { overPage } = useShellSidebar();
    const toggle = withToggle && (overPage || panel.sidebar?.collapsible !== 'none');

    return (
        <div className="flex min-h-control min-w-0 items-center gap-2 empty:hidden">
            {toggle && <SidebarToggle />}
            <PageBreadcrumbs title={title} breadcrumbs={breadcrumbs} />
        </div>
    );
}

/**
 * The panel's own shortcuts: the global search's key bindings, ⌘K or Ctrl+K unless set, which open the command
 * palette, and `?`, which opens the sheet of the shortcuts. A component of its own, so that the shortcuts that the
 * page's rows declare as they mount don't render the layout again.
 */
function KeyboardShortcuts({
    openPalette,
    openSheet,
}: {
    openPalette: (open: boolean) => void;
    openSheet: (open: boolean) => void;
}) {
    const t = useTranslator();
    const { panel } = usePage().props;
    useKeyBindings([
        {
            id: 'halogen:command-palette',
            label: t('shortcuts.open_palette'),
            keys: paletteKeys(panel),
            isPanel: true,
            run: () => openPalette(true),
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
}
