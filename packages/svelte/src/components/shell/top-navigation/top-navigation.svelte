<script lang="ts">
    import Icon from '@/components/icon.svelte';
    import { useNavLinks } from '@/components/shell/nav-main';
    import {
        NavigationMenu,
        NavigationMenuContent,
        NavigationMenuItem,
        NavigationMenuList,
        NavigationMenuTrigger,
        navigationMenuTriggerStyle,
    } from '@/components/ui/navigation-menu';
    import { useTranslator } from '@/lib/i18n';
    import TopLink from './top-link.svelte';

    const nav = useNavLinks();
    const t = useTranslator();
    const links = $derived(
        [...nav.home, ...nav.ungrouped.flatMap((group) => group.items.map(nav.link))].flatMap((item) => [
            item,
            ...item.children,
        ]),
    );
</script>

<NavigationMenu aria-label={t('layout.navigation')} data-halogen-navigation="" class="min-w-0">
    <NavigationMenuList>
        {#each links as item (item.url)}
            <NavigationMenuItem
                data-halogen-navigation-item=""
                data-halogen-state={item.active ? 'active' : 'inactive'}
            >
                <TopLink path={nav.path} {item} class={navigationMenuTriggerStyle()} />
            </NavigationMenuItem>
        {/each}
        {#each nav.grouped as group (group.label)}
            {const items = $derived(group.items.map(nav.link))}
            {const isCurrent = $derived(items.some((item) => item.active || item.childActive))}
            <NavigationMenuItem value={group.label ?? undefined} data-halogen-navigation-group="">
                <NavigationMenuTrigger data-current={isCurrent ? '' : undefined}>
                    {#if group.icon}<Icon name={group.icon} />{/if}
                    {group.label}
                </NavigationMenuTrigger>
                <NavigationMenuContent>
                    <ul class="flex w-64 flex-col gap-0.5">
                        {#each items as item (item.url)}
                            <li
                                data-halogen-navigation-item=""
                                data-halogen-state={item.active ? 'active' : 'inactive'}
                            >
                                <TopLink path={nav.path} {item} />
                                {#if item.children.length > 0}
                                    <ul class="ms-4 flex flex-col gap-0.5 border-s ps-1">
                                        {#each item.children as child (child.url)}
                                            <li
                                                data-halogen-navigation-item=""
                                                data-halogen-state={child.active ? 'active' : 'inactive'}
                                            >
                                                <TopLink path={nav.path} item={child} />
                                            </li>
                                        {/each}
                                    </ul>
                                {/if}
                            </li>
                        {/each}
                    </ul>
                </NavigationMenuContent>
            </NavigationMenuItem>
        {/each}
    </NavigationMenuList>
</NavigationMenu>
