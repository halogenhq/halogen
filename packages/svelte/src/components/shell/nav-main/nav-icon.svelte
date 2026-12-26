<script lang="ts">
    import FileTextIcon from '@lucide/svelte/icons/file-text';
    import LayoutGridIcon from '@lucide/svelte/icons/layout-grid';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import Icon from '@/components/icon.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    let { link }: { link: Pick<NavLink, 'icon' | 'isDashboard'> } = $props();
</script>

{#if link.isDashboard}
    <AliasedIcon alias="dashboardNavigationItem" fallback={LayoutGridIcon} />
{:else if link.icon}
    <Icon name={link.icon} />
{:else}
    <FileTextIcon />
{/if}
