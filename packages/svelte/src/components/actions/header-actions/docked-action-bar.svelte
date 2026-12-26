<script lang="ts">
    import type { Action, ActionItem } from '@halogenhq/core';
    import { headerSlots, type PrimaryChoice } from '@halogenhq/core/action-items';
    import type { Snippet } from 'svelte';
    import { DockedActions, usePageDock } from '@/components/patterns/page-header';
    import HeaderActionBar from './header-action-bar.svelte';
    import type { States } from './slots';

    // The bar of a page's own header. A phone leaves the page's own controls beside the title, and docks the actions at
    // the bottom of the window: the main one at its width with the others in its menu, or all of them in the menu of the
    // form's bar, whose Save is the main one.
    let {
        controls,
        ...bar
    }: {
        items: ActionItem[];
        states: States;
        running?: string;
        choice: PrimaryChoice;
        onRun: (action: Action, trigger: HTMLElement | null) => void;
        controls?: Snippet;
    } = $props();
    const docked = $derived(bar.choice === 'outlined' ? 'none' : bar.choice);
    const place = usePageDock(() => !!headerSlots(bar.items, (action) => !!bar.states[action.name], docked).primary);
</script>

{#if place.current}
    <DockedActions place={place.current}><HeaderActionBar {...bar} choice={docked} /></DockedActions>
    {@render controls?.()}
{:else}
    <HeaderActionBar {...bar} {controls} />
{/if}
