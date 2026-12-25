<script lang="ts">
    import { colorClass, type Action, type RecordActionState } from '@halogenhq/core';
    import { onRecord } from '@halogenhq/core/action-items';
    import { startsAction } from '@/components/actions/action-chunks';
    import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
    import { usePanel } from '@/lib/panel-context.svelte';
    import { linkOf } from './context';
    import LinkElement from './link-element.svelte';
    import MenuItemContent from './menu-item-content.svelte';

    let {
        action: schema,
        state,
        running,
        bulk = false,
        onRun,
    }: {
        action: Action;
        state: RecordActionState;
        running: boolean;
        bulk?: boolean;
        // The menu closes on run, so the focus returns to its trigger.
        onRun: () => void;
    } = $props();
    const panel = usePanel();
    const action = $derived(onRecord(schema, state));
    const look = $derived.by(() => {
        const { color } = action;
        return {
            variant: color === 'danger' ? ('destructive' as const) : ('default' as const),
            class: color && color !== 'danger' ? colorClass(color, 'text') : undefined,
        };
    });
    const link = $derived(
        state.url && !state.disabled && !action.inModal ? linkOf(state.url, action, panel.current.path) : undefined,
    );
</script>

{#if link}
    <DropdownMenuItem {...look}>
        {#snippet render({ props })}
            <LinkElement {...props} {link}><MenuItemContent {action} {state} {running} {bulk} /></LinkElement>
        {/snippet}
    </DropdownMenuItem>
{:else}
    <DropdownMenuItem
        {...look}
        {...startsAction(schema)}
        disabled={state.disabled === true || running}
        onSelect={() => onRun()}
    >
        <MenuItemContent {action} {state} {running} {bulk} />
    </DropdownMenuItem>
{/if}
