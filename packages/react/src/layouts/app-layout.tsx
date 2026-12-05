import { Head, usePage } from '@inertiajs/react';
import { prepareAnnouncements } from '@ui-sdk/core';
import { cn } from 'cn';
import { lazy, Suspense, useEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import { AppSidebar } from '@/components/app-sidebar';
import { AppSidebarHeader } from '@/components/app-sidebar-header';
import { NetworkStatus } from '@/components/network-status';
import { RenderHook } from '@/components/render-hook';
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { useKeyBindingListener, useKeyBindings } from '@/hooks/use-key-bindings';
import { useRecentRecordTracking } from '@/hooks/use-recent-records';
import { useRouteFocus } from '@/hooks/use-route-focus';
import { useTranslator } from '@/lib/i18n';
import { MAX_WIDTHS } from '@/lib/width';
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
 * The persistent layout of the panel's pages: the sidebar stays mounted across visits. Each page passes its title,
 * breadcrumbs, header actions and its own content width through its `layout` property. A skip link leads past the
 * sidebar and the header to the page's heading, where the focus also lands after a visit. The render hooks of the
 * document and the content render here, and those of the sidebar in `AppSidebar`.
 *
 * The content keeps to the middle, no wider than the page's width or the panel's (1280 px unless set, D45), while the
 * top bar spans the window. Every flex column down to the content is `min-w-0`, so that a wide table scrolls in its own
 * box rather than widening the page, and the heading wraps, with the header's actions under it when they don't fit.
 *
 * The layout listens for the page's keyboard shortcuts, and remembers the records that the user opens, which the command
 * palette offers. Under the top bar, a banner shows while the browser is offline, and a visit that the network fails
 * toasts with a Retry button (`NetworkStatus`).
 */
export default function AppLayout({
    title,
    breadcrumbs = [],
    actions,
    maxContentWidth,
    children,
}: LayoutProps & { children: ReactNode }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const pageTitle = `${title} · ${panel.brandName}`;
    const heading = useRef<HTMLHeadingElement>(null);
    useRouteFocus(heading, pageTitle);
    useRecentRecordTracking();
    // UI SDK's live regions, which `announce` and the toasts write to, exist before the first announcement, as some
    // screen readers need.
    useEffect(() => prepareAnnouncements(document), []);

    return (
        <SidebarProvider
            data-halogen-layout=""
            // As the user left it on their last visit, which its cookie tells the server.
            defaultOpen={!panel.sidebar?.isCollapsed}
            breakpoint={panel.sidebar?.breakpoint ?? undefined}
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
            <AppSidebar />
            <SidebarInset>
                <AppSidebarHeader title={title} breadcrumbs={breadcrumbs.length ? breadcrumbs : [{ title }]} />
                <NetworkStatus />
                <div
                    className={cn(
                        'mx-auto flex w-full min-w-0 flex-1 flex-col gap-6 p-6',
                        MAX_WIDTHS[maxContentWidth ?? panel.maxContentWidth ?? '7xl'],
                    )}
                >
                    <RenderHook hook="contentBefore" />
                    <div data-halogen-page-header="" className="flex flex-wrap items-center justify-between gap-4">
                        <h1
                            id={CONTENT_ID}
                            ref={heading}
                            tabIndex={-1}
                            className="min-w-0 text-2xl font-semibold tracking-tight wrap-break-word outline-none"
                        >
                            {title}
                        </h1>
                        {actions && (
                            <div data-slot="page-header-actions" className="min-w-0">
                                {actions}
                            </div>
                        )}
                    </div>
                    {children}
                    <RenderHook hook="contentAfter" />
                </div>
            </SidebarInset>
            <KeyboardShortcuts />
            <RenderHook hook="bodyEnd" />
        </SidebarProvider>
    );
}

/**
 * The panel's keyboard: the listener of the page's shortcuts, ⌘K or Ctrl+K, which opens the command palette, and `?`,
 * which opens the sheet of the shortcuts. A component of its own, so that the shortcuts that the page's rows declare as
 * they mount don't render the layout again.
 */
function KeyboardShortcuts() {
    const t = useTranslator();
    const [palette, setPalette] = useState({ open: false, loaded: false });
    const [sheet, setSheet] = useState({ open: false, loaded: false });
    const openPalette = (open: boolean) => setPalette({ open, loaded: true });
    const openSheet = (open: boolean) => setSheet({ open, loaded: true });
    useKeyBindings([
        {
            id: 'halogen:command-palette',
            label: t('shortcuts.open_palette'),
            keys: ['mod+k'],
            isPanel: true,
            run: () => openPalette(true),
        },
        {
            id: 'halogen:shortcuts',
            label: t('shortcuts.open_sheet'),
            keys: ['shift+/'],
            isPanel: true,
            run: () => openSheet(true),
        },
    ]);
    useKeyBindingListener();

    return (
        <>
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
        </>
    );
}
