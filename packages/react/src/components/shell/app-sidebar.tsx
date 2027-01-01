import { PanelLeftIcon, XIcon } from 'lucide-react';
import { memo, useCallback, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { EnvironmentBadge } from '@/components/environment-indicator';
import { PanelLink } from '@/components/panel-link';
import { NameTip } from '@/components/patterns/tip';
import { NavMain } from '@/components/shell/nav-main';
import { NavUser } from '@/components/shell/nav-user';
import { RenderHook } from '@/components/render-hook';
import { Button } from '@/components/patterns/button';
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
import { useCloseOnVisit } from '@/hooks/use-close-on-visit';
import { useCoversWindowBottom } from '@/hooks/use-covers-window-bottom';
import { SIDEBAR_KEYS, useShellSidebar, useSidebarShortcut } from '@/hooks/use-shell-sidebar';
import { body } from '@/lib/body';
import { cn } from '@/lib/cn';
import { useDirection, useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { usePanel } from '@/lib/panel-context';

const SIDEBAR_ID = 'halogen-sidebar';

// Only a panel with tenants draws the tenant menu.
export const TenantMenu = lazyExport(() => import('@/components/shell/tenant-menu'), 'TenantMenu');

// As high as the menu's trigger, so that what follows it doesn't move as it arrives (UX-062).
export function TenantMenuPlaceholder({ placement }: { placement: 'sidebar' | 'topbar' }) {
    return placement === 'sidebar' ? (
        <Skeleton className="h-12 w-full group-data-[collapsible=icon]:size-8" />
    ) : (
        <Skeleton className="h-10 w-40 shrink-0" />
    );
}

// Pulled out by `className` where its icon, rather than its box, lines up with what is under it.
export function SidebarToggle({ className }: { className?: string }) {
    const t = useTranslator();
    const { overPage, expanded, toggle } = useShellSidebar();
    return (
        <NameTip
            name={t('layout.sidebar.toggle')}
            keys={SIDEBAR_KEYS}
            container={body}
            render={
                <Button
                    variant="ghost"
                    size="icon-sm"
                    className={className}
                    data-sidebar="trigger"
                    aria-expanded={expanded}
                    aria-controls={overPage ? undefined : SIDEBAR_ID}
                    onClick={toggle}
                />
            }
        >
            <PanelLeftIcon aria-hidden="true" className="rtl:rotate-180" />
        </NameTip>
    );
}

// Below its breakpoint the sidebar is a sheet over the page even when it never collapses, so that a phone or a
// portrait tablet keeps its width for the page.
export const AppSidebar = memo(function AppSidebar() {
    const panel = usePanel();
    const t = useTranslator();
    const { overPage, collapsed, openOverPage, setOpenOverPage } = useShellSidebar();
    useSidebarShortcut();
    useCoversWindowBottom(overPage && openOverPage);
    useCloseOnVisit(
        overPage && openOverPage,
        useCallback(() => setOpenOverPage(false), [setOpenOverPage]),
    );
    // The sidebar sits at the inline start: the left edge, or the right in a right-to-left page.
    const side = useDirection() === 'rtl' ? 'right' : 'left';
    const collapsible = panel.sidebar?.collapsible ?? 'icon';
    const content = (
        <>
            <SidebarHeader>
                <SidebarMenu className={cn(overPage && 'pe-8')}>
                    <SidebarMenuItem>
                        <SidebarMenuButton
                            size="lg"
                            render={<PanelLink href={panel.homeUrl ?? (panel.path || '/')} prefetch />}
                        >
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
                                    <BrandMonogram
                                        panel={panel}
                                        className="bg-sidebar-accent-foreground text-sidebar-accent"
                                    />
                                    <span className="truncate font-semibold">{panel.brandName}</span>
                                </>
                            )}
                        </SidebarMenuButton>
                    </SidebarMenuItem>
                </SidebarMenu>
                {overPage && !panel.withoutTopbar && <EnvironmentBadge className="px-2 sm:hidden" />}
                {panel.tenant?.menu && (
                    <Suspense fallback={<TenantMenuPlaceholder placement="sidebar" />}>
                        <TenantMenu placement="sidebar" />
                    </Suspense>
                )}
            </SidebarHeader>
            {/* What scrolls under the brand and the tenant menu fades, and the focus lands below the fade. The
                rail scrolls nothing, where Chromium would keep the fade of the list as it was. */}
            <SidebarContent className="scroll-pt-10 scroll-pb-1 supports-[animation-timeline:scroll()]:scroll-fade-t group-data-[collapsible=icon]:animate-none">
                <RenderHook hook="sidebarNavStart" />
                <NavMain />
                <RenderHook hook="sidebarNavEnd" />
            </SidebarContent>
            <SidebarFooter className="empty:hidden">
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
                {content}
            </SidebarSheet>
        );
    }
    return (
        <Sidebar
            side={side}
            collapsible={collapsible}
            variant="inset"
            // The registry gives a sidebar that never collapses no variant, which the frame beside it reads, and lets
            // it scroll away with the page.
            {...(collapsible === 'none' && { 'data-variant': 'inset', className: 'peer sticky top-0 h-svh p-2' })}
            id={SIDEBAR_ID}
            data-halogen-sidebar=""
            data-halogen-state={collapsed ? 'collapsed' : 'expanded'}
            role="complementary"
            aria-label={t('layout.sidebar.heading')}
        >
            {content}
            {/* Its line runs beside the page's frame, between the round corners. */}
            {collapsible !== 'none' && (
                <SidebarRail
                    aria-label={t('layout.sidebar.toggle')}
                    title={undefined}
                    className="after:-ms-0.5 after:inset-y-[calc(var(--spacing)*2+var(--radius-xl))]"
                />
            )}
        </Sidebar>
    );
});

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
                className="w-72 gap-0 bg-sidebar p-0 text-sidebar-foreground"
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
