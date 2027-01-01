<script lang="ts">
    import type { ActionGroup, ActionView } from '@halogenhq/core';
    import MoreHorizontalIcon from '@lucide/svelte/icons/more-horizontal';
    import type { MenuController } from '@ui-sdk/svelte/menu';
    import { TriggerContent } from '@/components/actions/action-trigger';
    import Icon from '@/components/icon.svelte';
    import ActionButton from '@/components/patterns/action-button.svelte';
    import { DropdownMenuTrigger } from '@/components/ui/dropdown-menu';
    import type { MenuTarget } from './context';

    let {
        group,
        view,
        label,
        joined,
        inline,
        controller,
        payload,
        ...props
    }: {
        group: ActionGroup;
        view: ActionView;
        label: string;
        joined: boolean;
        inline: boolean;
        controller?: MenuController<MenuTarget>;
        payload?: MenuTarget;
        [name: string]: unknown;
    } = $props();
</script>

{#snippet icon()}
    {#if group.icon}<Icon name={group.icon} />{:else}<MoreHorizontalIcon />{/if}
{/snippet}

<DropdownMenuTrigger {...props} {controller} {payload}>
    {#snippet render({ props })}
        <ActionButton
            {view}
            size={group.size}
            color={group.color}
            outlined={group.outlined}
            {joined}
            {inline}
            aria-label={view === 'iconButton' || group.labeledFrom ? label : undefined}
            {...props}
        >
            <TriggerContent {view} look={group} {label} icon={group.icon || view === 'iconButton' ? icon : undefined} />
        </ActionButton>
    {/snippet}
</DropdownMenuTrigger>
