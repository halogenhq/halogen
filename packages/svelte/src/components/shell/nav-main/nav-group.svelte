<script lang="ts">
    import type { NavigationGroup } from '@halogenhq/core';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import AliasedIcon from '@/components/aliased-icon.svelte';
    import { Collapsible, CollapsibleContent, CollapsibleTrigger } from '@/components/ui/collapsible';
    import { SidebarGroup, SidebarGroupLabel } from '@/components/ui/sidebar';
    import NavLinks from './nav-links.svelte';
    import type { NavLink } from './use-nav-links.svelte';

    let {
        group,
        path,
        links,
        collapsed,
        open = $bindable(),
    }: { group: NavigationGroup; path: string; links: NavLink[]; collapsed: boolean; open: boolean } = $props();
</script>

{#if group.collapsible}
    <Collapsible bind:open>
        {#snippet render({ props, state, children })}
            <SidebarGroup
                {...props}
                data-halogen-navigation-group=""
                data-halogen-state={open ? 'expanded' : 'collapsed'}
            >
                {@render children?.(state)}
            </SidebarGroup>
        {/snippet}
        <SidebarGroupLabel class="group/label w-full hover:bg-sidebar-accent hover:text-sidebar-accent-foreground">
            {#snippet render({ props, children })}
                <CollapsibleTrigger {...props}>{@render children?.()}</CollapsibleTrigger>
            {/snippet}
            <span>{group.label}</span>
            <AliasedIcon
                alias="sidebarGroupCollapseButton"
                fallback={ChevronRightIcon}
                class="ms-auto transition-transform rtl:rotate-180 group-data-open/label:rotate-90 rtl:group-data-open/label:rotate-90"
            />
        </SidebarGroupLabel>
        <CollapsibleContent><NavLinks {path} {collapsed} {links} /></CollapsibleContent>
    </Collapsible>
{:else}
    <SidebarGroup data-halogen-navigation-group="" data-halogen-state="expanded">
        <SidebarGroupLabel>{group.label}</SidebarGroupLabel>
        <NavLinks {path} {collapsed} {links} />
    </SidebarGroup>
{/if}
