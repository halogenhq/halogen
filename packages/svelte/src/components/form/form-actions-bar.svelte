<script lang="ts">
    import type { Snippet } from 'svelte';
    import { PageActionsSlot } from '@/components/patterns/page-header';
    import StickyActionBar from '@/components/patterns/sticky-action-bar.svelte';

    // The toasts rise above a `sticky` bar, which stays at the bottom of the window while the form runs past it. On a
    // phone it holds the page's other actions too, behind their menu.
    let {
        sticky,
        class: className,
        children,
    }: {
        sticky: boolean;
        // The card's of a `sticky` bar.
        class?: string;
        children: Snippet;
    } = $props();
</script>

{#if sticky}
    <StickyActionBar class={className}>
        {@render children()}
        <PageActionsSlot />
    </StickyActionBar>
{:else}
    <div class="flex flex-wrap items-center gap-2">{@render children()}</div>
{/if}
