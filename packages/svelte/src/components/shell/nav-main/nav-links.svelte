<script lang="ts">
    import { SidebarMenu } from '@/components/ui/sidebar';
    import NavItem from './nav-item.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    let { path, collapsed, links }: { path: string; collapsed: boolean; links: NavLink[] } = $props();
</script>

<SidebarMenu>
    {#each links as item (item.url)}<NavItem {path} {collapsed} {item} />{/each}
</SidebarMenu>
