import { Link, usePage } from '@inertiajs/react';
import { HexagonIcon } from 'lucide-react';
import { BrandLogo } from '@/components/brand-logo';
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

/**
 * The panel's sidebar: the brand, the navigation and the user menu. It collapses as the panel's `sidebar` says, and,
 * collapsed to its icons, shows the `brandLogoCollapsed` instead of a logo it has no room for.
 */
export function AppSidebar() {
    const { panel } = usePage().props;
    const { state, isMobile } = useSidebar();
    const collapsible = panel.sidebar?.collapsible ?? 'icon';
    const collapsed = state === 'collapsed' && !isMobile;

    return (
        <Sidebar collapsible={collapsible} variant="inset">
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size="lg" render={<Link href={panel.path} prefetch />}>
                            {collapsed && panel.brandLogoCollapsed ? (
                                <img
                                    src={panel.brandLogoCollapsed}
                                    alt={panel.brandName}
                                    className="size-8 object-contain"
                                />
                            ) : panel.brandLogo ? (
                                <BrandLogo panel={panel} className="max-w-full object-contain object-left" />
                            ) : (
                                <>
                                    <div className="flex aspect-square size-8 items-center justify-center rounded-lg bg-sidebar-primary text-sidebar-primary-foreground">
                                        <HexagonIcon className="size-4" />
                                    </div>
                                    <span className="truncate font-semibold">{panel.brandName}</span>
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
                <RenderHook hook="userMenuBefore" />
                <NavUser placement="sidebar" />
                <RenderHook hook="userMenuAfter" />
            </SidebarFooter>
            {collapsible !== 'none' && <SidebarRail />}
        </Sidebar>
    );
}
