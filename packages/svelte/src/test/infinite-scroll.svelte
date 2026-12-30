<script lang="ts">
    import type { Snippet } from 'svelte';

    // Inertia's `<InfiniteScroll>` on a page without a server, whose next page never comes.
    let { as = 'div', children }: { as?: string; children: Snippet } = $props();
</script>

<svelte:element this={as}>{@render children()}</svelte:element>
