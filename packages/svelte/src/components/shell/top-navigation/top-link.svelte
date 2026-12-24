<script lang="ts">
    import { NavBadge, NavIcon, NavLinkElement, type NavLink } from '@/components/shell/nav-main';
    import { NavigationMenuLink } from '@/components/ui/navigation-menu';

    let { path, item, class: className }: { path: string; item: NavLink; class?: string } = $props();
    const badge = $derived(item.badge && `top-nav-badge-${item.url}`);
</script>

<NavigationMenuLink current={item.active} class={className}>
    {#snippet render({ props })}
        <NavLinkElement {...props} {path} {item} describedBy={badge}>
            <NavIcon link={item} />
            <span class="flex-1 truncate">{item.label}</span>
            {#if item.badge}<NavBadge badge={item.badge} id={badge} />{/if}
        </NavLinkElement>
    {/snippet}
</NavigationMenuLink>
