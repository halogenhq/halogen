import { Link, usePage } from '@inertiajs/react';
import { PanelLeftIcon, XIcon } from 'lucide-react';
import { lazy, type CSSProperties, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { NavMain } from '@/components/nav-main';
import { NavUser } from '@/components/nav-user';
import { RenderHook } from '@/components/render-hook';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { Sheet, SheetClose, SheetContent, SheetHeader, SheetTitle } from '@/components/ui/sheet';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarRail,
} from '@/components/ui/sidebar';
import { useShellSidebar } from '@/hooks/use-shell-sidebar';
import { cn } from '@/lib/cn';
import { useDirection, useTranslator } from '@/lib/i18n';

/** The docked sidebar's id, which the toggles that open and close it control. */
const SIDEBAR_ID = 'halogen-sidebar';

// Only a panel with tenants draws the tenant menu.
export const TenantMenu = lazy(() =>
    import('@/components/tenant-menu').then((module) => ({ default: module.TenantMenu })),
);

/**
 * The tenant menu's place while its code loads, as high as its trigger, so that the navigation under it in the sidebar,
 * or the breadcrumbs beside it in the top bar, don't move as it arrives.
 */
export function TenantMenuPlaceholder({ placement }: { placement: 'sidebar' | 'topbar' }) {
    return placement === 'sidebar' ? (
        <Skeleton className="h-12 w-full group-data-[collapsible=icon]:size-8" />
    ) : (
        <Skeleton className="h-10 w-40 shrink-0" />
    );
}

/** The width of the sidebar over the page, the registry's on a phone. */
const SIDEBAR_WIDTH_OVER_PAGE = '18rem';

/**
 * The sidebar's toggle, in the top bar or at the head of the content: it opens the sidebar over the page below its
 * breakpoint, and collapses or expands the docked one from there up, which it then controls.
 */
export function SidebarToggle() {
    const t = useTranslator();
    const { overPage, expanded, toggle } = useShellSidebar();
    return (
        <Button
            variant="ghost"
            size="icon-sm"
            data-sidebar="trigger"
            aria-label={t('layout.sidebar.toggle')}
            aria-expanded={expanded}
            aria-controls={overPage ? undefined : SIDEBAR_ID}
            onClick={toggle}
        >
            <PanelLeftIcon aria-hidden="true" className="rtl:rotate-180" />
        </Button>
    );
}

/**
 * The panel's sidebar: the brand, the tenant menu of a panel with tenants, the navigation, the bell when the panel
 * places it here, and the user menu, on the page's chrome tone apart from it by a hairline (D45). Docked, it is a landmark that its toggles control, and it
 * collapses as the panel's `sidebar` says. Collapsed to its icons, it shows the `brandLogoCollapsed` instead of a logo
 * it has no room for, or else the brand's monogram, which also stands beside the brand name of a panel without a logo.
 * Below its breakpoint it is a sheet over the page, named in the panel's language, even when it never collapses, so
 * that a phone or a portrait tablet keeps its width for the page.
 */
export function AppSidebar() {
    const { panel } = usePage().props;
    const t = useTranslator();
    const { overPage, collapsed, openOverPage, setOpenOverPage } = useShellSidebar();
    // The sidebar sits at the inline start: the left edge, or the right in a right-to-left page.
    const side = useDirection() === 'rtl' ? 'right' : 'left';
    const collapsible = panel.sidebar?.collapsible ?? 'icon';
    const body = (
        <>
            <SidebarHeader className={cn(overPage && 'pe-10')}>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size="lg" render={<Link href={panel.homeUrl ?? panel.path} prefetch />}>
                            {collapsed && panel.brandLogoCollapsed ? (
                                <img
                                    src={panel.brandLogoCollapsed}
                                    alt={panel.brandName}
                                    className="size-8 object-contain"
                                />
                            ) : panel.brandLogo && !collapsed ? (
                                <BrandLogo
                                    panel={panel}
                                    className="max-w-full object-contain object-left rtl:object-right"
                                />
                            ) : (
                                <>
                                    <BrandMonogram panel={panel} />
                                    <span className="truncate font-semibold text-sidebar-accent-foreground">
                                        {panel.brandName}
                                    </span>
                                </>
                            )}
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
                {panel.tenant?.menu && (
                    <Suspense fallback={<TenantMenuPlaceholder placement="sidebar" />}>
                        <TenantMenu placement="sidebar" />
                    </Suspense>
                )}
            </SidebarHeader>
            <SidebarContent>
                <RenderHook hook="sidebarNavStart" />
                <NavMain />
                <RenderHook hook="sidebarNavEnd" />
            </SidebarContent>
            <SidebarFooter>
                <DatabaseNotificationsTrigger placement="sidebar" />
                <RenderHook hook="userMenuBefore" />
                <NavUser placement="sidebar" />
                <RenderHook hook="userMenuAfter" />
            </SidebarFooter>
        </>
    );

    if (overPage) {
        return (
            <SidebarSheet
                side={side}
                open={openOverPage}
                onOpenChange={setOpenOverPage}
                heading={t('layout.sidebar.heading')}
                closeLabel={t('layout.close')}
            >
                {body}
            </SidebarSheet>
        );
    }
    return (
        <Sidebar
            side={side}
            collapsible={collapsible}
            id={SIDEBAR_ID}
            data-halogen-sidebar=""
            data-halogen-state={collapsed ? 'collapsed' : 'expanded'}
            role="complementary"
            aria-label={t('layout.sidebar.heading')}
        >
            {body}
            {collapsible !== 'none' && (
                <SidebarRail aria-label={t('layout.sidebar.toggle')} title={t('layout.sidebar.toggle')} />
            )}
        </Sidebar>
    );
}

/**
 * The sidebar over the page: a sheet from the window's edge at `side`, where the docked sidebar sits, named by
 * `heading`, with a close button at the end of the brand's row, which makes room for it.
 */
function SidebarSheet({
    side,
    open,
    onOpenChange,
    heading,
    closeLabel,
    children,
}: {
    side: 'left' | 'right';
    open: boolean;
    onOpenChange: (open: boolean) => void;
    heading: string;
    closeLabel: string;
    children: ReactNode;
}) {
    return (
        <Sheet open={open} onOpenChange={onOpenChange}>
            <SheetContent
                side={side}
                showCloseButton={false}
                data-halogen-sidebar=""
                data-halogen-state="expanded"
                data-sidebar="sidebar"
                data-slot="sidebar"
                data-mobile="true"
                className="w-(--sidebar-width) gap-0 bg-sidebar p-0 text-sidebar-foreground"
                style={{ '--sidebar-width': SIDEBAR_WIDTH_OVER_PAGE } as CSSProperties}
            >
                <SheetHeader className="sr-only">
                    <SheetTitle>{heading}</SheetTitle>
                </SheetHeader>
                <div className="flex h-full w-full flex-col">{children}</div>
                <SheetClose
                    render={<Button variant="ghost" size="icon-sm" className="absolute end-2 top-2" />}
                    aria-label={closeLabel}
                >
                    <XIcon aria-hidden="true" />
                </SheetClose>
            </SheetContent>
        </Sheet>
    );
}
