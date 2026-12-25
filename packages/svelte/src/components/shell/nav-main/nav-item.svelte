<script lang="ts">
    import { countTone } from '@halogenhq/core';
    import { SidebarMenuBadge, SidebarMenuButton, SidebarMenuItem, SidebarMenuSub } from '@/components/ui/sidebar';
    import { cn } from '@/lib/cn';
    import BadgeDot from './badge-dot.svelte';
    import BadgeLabel from './badge-label.svelte';
    import NavChild from './nav-child.svelte';
    import NavIcon from './nav-icon.svelte';
    import NavLinkElement from './nav-link-element.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    let { path, collapsed, item }: { path: string; collapsed: boolean; item: NavLink } = $props();
    const badge = $derived(item.badge && `nav-badge-${item.url}`);
    const isCurrent = $derived(item.active || (collapsed && item.childActive));
</script>

<SidebarMenuItem data-halogen-navigation-item="" data-halogen-state={item.active ? 'active' : 'inactive'}>
    <SidebarMenuButton
        isActive={isCurrent}
        variant={isCurrent ? 'outline' : 'default'}
        tooltip={collapsed ? { text: item.label, side: 'inline-end' } : undefined}
        class={cn('relative', badge && 'pe-8')}
    >
        {#snippet render({ props, children })}
            <NavLinkElement {...props} {path} {item} describedBy={badge} {children} />
        {/snippet}
        <NavIcon link={item} />
        <span>{item.label}</span>
    </SidebarMenuButton>
    {#if item.badge}
        <SidebarMenuBadge id={badge} class={countTone(item.badge)}><BadgeLabel badge={item.badge} /></SidebarMenuBadge>
        <BadgeDot badge={item.badge} />
    {/if}
    {#if item.children.length > 0}
        <SidebarMenuSub class="border-s-0">
            {#each item.children as child (child.url)}<NavChild {path} item={child} />{/each}
        </SidebarMenuSub>
    {/if}
</SidebarMenuItem>
