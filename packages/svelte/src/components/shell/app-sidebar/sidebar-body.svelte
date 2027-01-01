<script lang="ts">
    import { BrandLogo, BrandMonogram } from '@/components/brand-logo';
    import { DatabaseNotificationsTrigger } from '@/components/database-notifications-trigger';
    import { EnvironmentBadge } from '@/components/environment-indicator';
    import PanelLink from '@/components/panel-link.svelte';
    import { RenderHook } from '@/components/render-hook';
    import { NavMain } from '@/components/shell/nav-main';
    import { NavUser } from '@/components/shell/nav-user';
    import {
        SidebarContent,
        SidebarFooter,
        SidebarHeader,
        SidebarMenu,
        SidebarMenuButton,
        SidebarMenuItem,
    } from '@/components/ui/sidebar';
    import { cn } from '@/lib/cn';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import TenantMenuPart from './tenant-menu-part.svelte';

    const context = usePanel();
    const panel = $derived(context.current);
    const shell = useShellSidebar();
</script>

<SidebarHeader>
    <SidebarMenu class={cn(shell.overPage && 'pe-8')}>
        <SidebarMenuItem>
            <SidebarMenuButton size="lg">
                {#snippet render({ props })}
                    <PanelLink {...props} href={panel.homeUrl ?? (panel.path || '/')} prefetch>
                        {#if shell.collapsed && panel.brandLogoCollapsed}
                            <img src={panel.brandLogoCollapsed} alt={panel.brandName} class="size-8 object-contain" />
                        {:else if panel.brandLogo && !shell.collapsed}
                            <BrandLogo {panel} class="max-w-full object-contain object-left rtl:object-right" />
                        {:else}
                            <BrandMonogram {panel} class="bg-sidebar-accent-foreground text-sidebar-accent" />
                            <span class="truncate font-semibold">{panel.brandName}</span>
                        {/if}
                    </PanelLink>
                {/snippet}
            </SidebarMenuButton>
        </SidebarMenuItem>
    </SidebarMenu>
    {#if shell.overPage && !panel.withoutTopbar}<EnvironmentBadge class="px-2 sm:hidden" />{/if}
    {#if panel.tenant?.menu}<TenantMenuPart placement="sidebar" />{/if}
</SidebarHeader>
<!-- What scrolls under the brand and the tenant menu fades, and the focus lands below the fade. The
     rail scrolls nothing, where Chromium would keep the fade of the list as it was. -->
<SidebarContent
    class="scroll-pt-10 scroll-pb-1 supports-[animation-timeline:scroll()]:scroll-fade-t group-data-[collapsible=icon]:animate-none"
>
    <RenderHook hook="sidebarNavStart" />
    <NavMain />
    <RenderHook hook="sidebarNavEnd" />
</SidebarContent>
<SidebarFooter class="not-has-[>*]:hidden">
    <DatabaseNotificationsTrigger placement="sidebar" />
    <RenderHook hook="userMenuBefore" />
    <NavUser placement="sidebar" />
    <RenderHook hook="userMenuAfter" />
</SidebarFooter>
