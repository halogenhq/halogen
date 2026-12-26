<script lang="ts">
    import { isPanelUrl, linkCacheTags } from '@halogenhq/core';
    import type { Snippet } from 'svelte';
    import PanelLink from '@/components/panel-link.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    // The element of a navigation item, which a menu's or a sidebar's own part draws itself as.
    let {
        path,
        item,
        describedBy,
        children,
        ...props
    }: {
        path: string;
        item: Pick<NavLink, 'url' | 'newTab' | 'active'>;
        describedBy?: string;
        children?: Snippet;
        [prop: string]: unknown;
    } = $props();
    const bound = $derived({
        ...props,
        href: item.url,
        'aria-describedby': describedBy,
        'aria-current': item.active ? ('page' as const) : undefined,
    });
</script>

{#if item.newTab}
    <a {...bound} target="_blank" rel="noopener noreferrer">{@render children?.()}</a>
{:else if isPanelUrl(item.url, path)}
    <PanelLink {...bound} prefetch cacheTags={linkCacheTags(path, item.url)}>{@render children?.()}</PanelLink>
{:else}
    <a {...bound}>{@render children?.()}</a>
{/if}
