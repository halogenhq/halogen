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
} from '@/components/ui/sidebar';

export function AppSidebar() {
    const { panel } = usePage().props;

    return (
        <Sidebar collapsible="icon" variant="inset">
            <SidebarHeader>
                <SidebarMenu>
                    <SidebarMenuItem>
                        <SidebarMenuButton size="lg" render={<Link href={panel.path} prefetch />}>
                            {panel.brandLogo ? (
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
                <NavUser />
                <RenderHook hook="userMenuAfter" />
            </SidebarFooter>
            <SidebarRail />
        </Sidebar>
    );
}
