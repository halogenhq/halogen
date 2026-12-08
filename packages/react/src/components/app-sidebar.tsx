import { Link, usePage } from '@inertiajs/react';
import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
import { NavMain } from '@/components/nav-main';
import { NavUser } from '@/components/nav-user';
import { RenderHook } from '@/components/render-hook';
import {
    Sidebar,
    SidebarContent,
    SidebarFooter,
    SidebarHeader,
    SidebarMenu,
    SidebarMenuButton,
    SidebarMenuItem,
    SidebarRail,
    useSidebar,
} from '@/components/ui/sidebar';
import { useTranslator } from '@/lib/i18n';

/** The docked sidebar's id, which the toggles that open and close it control. */
export const SIDEBAR_ID = 'halogen-sidebar';

/**
 * The panel's sidebar: the brand, the navigation, the bell when the panel places it here, and the user menu, on the
 * page's chrome tone apart from it by a
 * hairline (D45). It collapses as the panel's `sidebar` says. Collapsed to its icons, it shows the
 * `brandLogoCollapsed` instead of a logo it has no room for, or else the brand's monogram, which also stands beside
 * the brand name of a panel without a logo.
 */
export function AppSidebar() {
    const { panel } = usePage().props;
    const t = useTranslator();
    const { state, isMobile } = useSidebar();
    const collapsible = panel.sidebar?.collapsible ?? 'icon';
    const collapsed = state === 'collapsed' && !isMobile;
    // Docked, the sidebar is a landmark that its toggles control. Below the breakpoint it opens as a dialog, which
    // names itself, and the primitive hands these props to the dialog's root, which renders no element.
    const landmark = isMobile
        ? {}
        : { id: SIDEBAR_ID, role: 'complementary', 'aria-label': t('layout.sidebar.heading') };

    return (
        <Sidebar collapsible={collapsible} {...landmark}>
            <SidebarHeader>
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
                                <BrandLogo panel={panel} className="max-w-full object-contain object-left" />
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
            {collapsible !== 'none' && (
                <SidebarRail aria-label={t('layout.sidebar.toggle')} title={t('layout.sidebar.toggle')} />
            )}
        </Sidebar>
    );
}
