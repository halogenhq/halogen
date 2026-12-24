<script lang="ts">
    import type { Snippet } from 'svelte';
    import Portal from '@/components/portal.svelte';
    import type { DockPlace } from './context.svelte';
    import PageActionsBar from './page-actions-bar.svelte';

    // Draws the actions where `usePageDock` puts them, or in place without one.
    let { place, children }: { place?: DockPlace; children: Snippet } = $props();
</script>

{#if place}
    <Portal to={place.to}>
        {#if place.hasBar}<PageActionsBar isDock {children} />{:else}{@render children()}{/if}
    </Portal>
{:else}
    {@render children()}
{/if}
