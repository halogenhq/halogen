<script lang="ts">
    import { sectionKey } from '@halogenhq/core/action-run';
    import { setContext } from 'svelte';
    import { ActionTrigger, POPUP_CONTAINER, type PopupContainer } from '@/components/actions/action-trigger';
    import { ButtonGroup } from '@/components/ui/button-group';
    import ActionGroupMenu from './action-group-menu.svelte';
    import type { ActionGroupMenuProps } from './context';

    // Each section is a menu of its own at the row's end. The tooltips and menus render beside the row, so that its
    // corners stay its first and last buttons'.
    let { group, joined: _joined, ...menu }: ActionGroupMenuProps = $props();
    const { states, running, bulk = false, inline = false, onRun } = $derived(menu);
    let container = $state.raw<HTMLElement>();
    setContext<PopupContainer>(POPUP_CONTAINER, () => container);
</script>

<ButtonGroup>
    {#each group.group as item ('group' in item ? sectionKey(item) : item.name)}
        {#if 'group' in item}
            <ActionGroupMenu {...menu} group={item} joined />
        {:else if states[item.name]}
            <ActionTrigger
                action={{ outlined: group.outlined, size: group.size, ...item }}
                state={states[item.name]}
                view="button"
                running={running === item.name}
                {bulk}
                joined
                {inline}
                onRun={(trigger) => onRun(item, trigger)}
            />
        {/if}
    {/each}
</ButtonGroup>
<span bind:this={container} class="contents"></span>
