<script lang="ts">
    import { hasActiveChild, matches, readJson, writeJson, type NavigationGroup } from '@halogenhq/core';
    import { SidebarGroup } from '@/components/ui/sidebar';
    import { useTranslator } from '@/lib/i18n';
    import { useCurrentItemInView } from '@/lib/use-current-item-in-view.svelte';
    import { useBrowserState } from '@/lib/use-hydrated.svelte';
    import { useShellSidebar } from '@/lib/use-shell-sidebar.svelte';
    import NavGroupMenu from './nav-group-menu.svelte';
    import NavGroup from './nav-group.svelte';
    import NavLinks from './nav-links.svelte';
    import { useNavLinks } from './use-nav-links.svelte';

    // Every item shows its own icon, in groups too, so a group's icon stands for it only on the rail, as one menu of its
    // items.
    const nav = useNavLinks();
    const shell = useShellSidebar();
    const t = useTranslator();
    const here = $derived(nav.url.split('?')[0]);
    let element = $state.raw<HTMLElement | null>(null);
    useCurrentItemInView(
        () => element,
        () => here,
    );

    // The browser keeps the open groups by label across visits and reloads (D22).
    const key = () => `halogen:${nav.path}:navigation-groups`;
    const stored = useBrowserState<Record<string, boolean>>(
        () => ({}),
        () => readJson(key()) ?? {},
    );
    // The group of the current page shows it, whatever the browser kept, until the user closes the group on that page.
    let closedOn = $state<string>();
    const current = $derived(
        nav.grouped.find((group) =>
            group.items.some((item) => matches(item.activePattern, here) || hasActiveChild(item, here)),
        ),
    );
    const isOpen = (group: NavigationGroup) =>
        shell.collapsed ||
        (stored.current[group.label ?? ''] ?? !group.collapsed) ||
        (group === current && closedOn !== here);

    function setOpen(group: NavigationGroup, open: boolean) {
        if (!open) closedOn = here;
        stored.current = { ...stored.current, [group.label ?? '']: open };
        writeJson(key(), stored.current);
    }
</script>

<nav bind:this={element} aria-label={t('layout.navigation')} data-halogen-navigation="">
    <SidebarGroup>
        <NavLinks
            path={nav.path}
            collapsed={shell.collapsed}
            links={[...nav.home, ...nav.ungrouped.flatMap((group) => group.items.map(nav.link))]}
        />
    </SidebarGroup>
    {#each nav.grouped as group (group.label)}
        {#if shell.collapsed && group.icon}
            <NavGroupMenu {group} path={nav.path} links={group.items.map(nav.link)} />
        {:else}
            <NavGroup
                {group}
                path={nav.path}
                links={group.items.map(nav.link)}
                collapsed={shell.collapsed}
                bind:open={() => isOpen(group), (open) => setOpen(group, open)}
            />
        {/if}
    {/each}
</nav>
