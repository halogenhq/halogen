import { Head, usePage } from '@inertiajs/react';
import { useRef, type CSSProperties, type ReactNode } from 'react';
import { AppSidebar } from '@/components/app-sidebar';
import { AppSidebarHeader } from '@/components/app-sidebar-header';
import { LiveRegion } from '@/components/live-region';
import { RenderHook } from '@/components/render-hook';
import { SidebarInset, SidebarProvider } from '@/components/ui/sidebar';
import { useRouteFocus } from '@/hooks/use-route-focus';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

/** The id of the page's content, which the skip link leads to. Field ids are column names, so it is prefixed. */
const CONTENT_ID = 'halogen-content';

/**
 * The persistent layout of the panel's pages: the sidebar stays mounted across visits. Each page passes its title,
 * breadcrumbs and header actions through its `layout` property. A skip link leads past the sidebar and the header to
 * the page's heading, where the focus also lands after a visit. The render hooks of the document and the content render
 * here, and those of the sidebar in `AppSidebar`.
 */
export default function AppLayout({
    title,
    breadcrumbs = [],
    actions,
    children,
}: LayoutProps & { children: ReactNode }) {
    const { panel } = usePage().props;
    const t = useTranslator();
    const pageTitle = `${title} · ${panel.brandName}`;
    const heading = useRef<HTMLHeadingElement>(null);
    useRouteFocus(heading, pageTitle);

    return (
        <SidebarProvider
            // As the user left it on their last visit, which its cookie tells the server.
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
                className="sr-only focus:not-sr-only focus:fixed focus:top-2 focus:left-2 focus:z-50 focus:rounded-md focus:bg-background focus:px-3 focus:py-2 focus:text-sm focus:font-medium focus:shadow-md focus:ring-2 focus:ring-ring"
            >
                {t('layout.skip_to_content')}
            </a>
            <AppSidebar />
            <SidebarInset>
                <AppSidebarHeader title={title} breadcrumbs={breadcrumbs.length ? breadcrumbs : [{ title }]} />
                <div className="flex flex-1 flex-col gap-6 p-6">
                    <RenderHook hook="contentBefore" />
                    <div className="flex items-center justify-between gap-4">
                        <h1
                            id={CONTENT_ID}
                            ref={heading}
                            tabIndex={-1}
                            className="text-2xl font-semibold tracking-tight outline-none"
                        >
                            {title}
                        </h1>
                        {actions}
                    </div>
                    {children}
                    <RenderHook hook="contentAfter" />
                </div>
            </SidebarInset>
            <LiveRegion />
            <RenderHook hook="bodyEnd" />
        </SidebarProvider>
    );
}
