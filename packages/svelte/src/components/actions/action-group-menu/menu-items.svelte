<script lang="ts">
    import { builtinName, type Action, type ActionItem, type RecordActionState } from '@halogenhq/core';
    import { actionsOf } from '@halogenhq/core/action-run';
    import { ActionMenuItem } from '@/components/actions/action-trigger';
    import { DropdownMenuGroup, DropdownMenuLabel, DropdownMenuSeparator } from '@/components/ui/dropdown-menu';
    import { sectionKey } from './context';
    import MenuItems from './menu-items.svelte';

    let {
        items,
        states,
        running,
        bulk = false,
        onRun,
    }: {
        items: ActionItem[];
        states: Record<string, RecordActionState>;
        running?: string;
        bulk?: boolean;
        onRun: (action: Action) => void;
    } = $props();
    const shown = $derived(
        items.filter((item) =>
            'group' in item ? actionsOf(item.group).some((action) => states[action.name]) : states[item.name],
        ),
    );
</script>

{#each shown as item, index ('group' in item ? sectionKey(item) : item.name)}
    {#if 'group' in item}
        {#if index > 0}<DropdownMenuSeparator />{/if}
        <DropdownMenuGroup>
            {#if item.label}<DropdownMenuLabel>{item.label}</DropdownMenuLabel>{/if}
            <MenuItems items={item.group} {states} {running} {bulk} {onRun} />
        </DropdownMenuGroup>
        {#if index < shown.length - 1 && !('group' in shown[index + 1])}<DropdownMenuSeparator />{/if}
    {:else}
        {#if index > 0 && builtinName(item) === 'delete' && !('group' in shown[index - 1])}
            <DropdownMenuSeparator />
        {/if}
        <ActionMenuItem
            action={item}
            state={states[item.name]}
            running={running === item.name}
            {bulk}
            onRun={() => onRun(item)}
        />
    {/if}
{/each}
