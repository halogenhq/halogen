<script lang="ts">
    import { countTone } from '@halogenhq/core';
    import { SidebarMenuBadge, SidebarMenuSubButton, SidebarMenuSubItem } from '@/components/ui/sidebar';
    import { cn } from '@/lib/cn';
    import BadgeLabel from './badge-label.svelte';
    import NavLinkElement from './nav-link-element.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    let { path, item }: { path: string; item: NavLink } = $props();
    const badge = $derived(item.badge && `nav-badge-${item.url}`);
</script>

<SidebarMenuSubItem data-halogen-navigation-item="" data-halogen-state={item.active ? 'active' : 'inactive'}>
    <SidebarMenuSubButton isActive={item.active} class={cn('relative', badge && 'pe-8')}>
        {#snippet render({ props, children })}
            <NavLinkElement {...props} {path} {item} describedBy={badge} {children} />
        {/snippet}
        <span>{item.label}</span>
    </SidebarMenuSubButton>
    {#if item.badge}
        <SidebarMenuBadge id={badge} class={countTone(item.badge)}><BadgeLabel badge={item.badge} /></SidebarMenuBadge>
    {/if}
</SidebarMenuSubItem>
