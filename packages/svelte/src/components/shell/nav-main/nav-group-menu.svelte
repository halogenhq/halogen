<script lang="ts">
    import { mostUrgentBadge, type NavigationGroup } from '@halogenhq/core';
    import Icon from '@/components/icon.svelte';
    import {
        DropdownMenu,
        DropdownMenuContent,
        DropdownMenuGroup,
        DropdownMenuItem,
        DropdownMenuLabel,
        DropdownMenuTrigger,
    } from '@/components/ui/dropdown-menu';
    import { SidebarGroup, SidebarMenu, SidebarMenuButton, SidebarMenuItem } from '@/components/ui/sidebar';
    import BadgeDot from './badge-dot.svelte';
    import NavBadge from './nav-badge.svelte';
    import NavIcon from './nav-icon.svelte';
    import NavLinkElement from './nav-link-element.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    let { group, path, links }: { group: NavigationGroup; path: string; links: NavLink[] } = $props();
    const items = $derived(links.flatMap((item) => [item, ...item.children]));
    const isCurrent = $derived(items.some((item) => item.active));
</script>

<SidebarGroup data-halogen-navigation-group="" data-halogen-state="collapsed">
    <SidebarMenu>
        <SidebarMenuItem>
            <DropdownMenu>
                <SidebarMenuButton
                    isActive={isCurrent}
                    variant={isCurrent ? 'outline' : 'default'}
                    class="relative"
                    tooltip={group.label ? { text: group.label, side: 'inline-end' } : undefined}
                >
                    {#snippet render({ props, children })}
                        <DropdownMenuTrigger {...props}>{@render children?.()}</DropdownMenuTrigger>
                    {/snippet}
                    {#if group.icon}<Icon name={group.icon} />{/if}
                    <span>{group.label}</span>
                </SidebarMenuButton>
                <BadgeDot badge={mostUrgentBadge(items.flatMap((item) => (item.badge ? [item.badge] : [])))} />
                <DropdownMenuContent side="inline-end" align="start" class="min-w-48">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>{group.label}</DropdownMenuLabel>
                        {#each items as item (item.url)}
                            <DropdownMenuItem
                                data-halogen-navigation-item=""
                                data-halogen-state={item.active ? 'active' : 'inactive'}
                            >
                                {#snippet render({ props })}
                                    <NavLinkElement {...props} {path} {item}>
                                        <NavIcon link={item} />
                                        <span class="flex-1">{item.label}</span>
                                        {#if item.badge}<NavBadge badge={item.badge} />{/if}
                                    </NavLinkElement>
                                {/snippet}
                            </DropdownMenuItem>
                        {/each}
                    </DropdownMenuGroup>
                </DropdownMenuContent>
            </DropdownMenu>
        </SidebarMenuItem>
    </SidebarMenu>
</SidebarGroup>
