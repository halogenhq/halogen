<script lang="ts">
    import type { ActionGroup } from '@halogenhq/core';
    import { createMenuController } from '@ui-sdk/svelte/menu';
    import { setContext, type Snippet } from 'svelte';
    import { DropdownMenu } from '@/components/ui/dropdown-menu';
    import { SHARED_MENUS, type MenuTarget, type SharedMenuOf } from './context';
    import MenuContent from './menu-content.svelte';

    // One menu for each of `groups`, which the rows in `children` share. Its `items` are drawn as the table renders, so
    // an open menu follows its row.
    let {
        groups,
        items,
        children: rows,
    }: {
        groups: ActionGroup[];
        items: Snippet<[group: ActionGroup, target: MenuTarget]>;
        children: Snippet;
    } = $props();

    // By their place, so that a menu stays open when a visit brings the groups anew.
    const count = $derived(groups.length);
    const controllers = $derived(Array.from({ length: count }, () => createMenuController<MenuTarget>()));
    const shared = $derived(new Map(groups.map((group, index) => [group, controllers[index]])));
    setContext<SharedMenuOf>(SHARED_MENUS, (group) => shared.get(group));
</script>

{@render rows()}
{#each groups as group, index (index)}
    <DropdownMenu controller={controllers[index]}>
        <MenuContent {group}>
            {#snippet children(state)}
                {#if state.payload}{@render items(group, state.payload as MenuTarget)}{/if}
            {/snippet}
        </MenuContent>
    </DropdownMenu>
{/each}
