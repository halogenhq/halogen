<script module lang="ts">
    import type { Snippet } from 'svelte';

    // Draws a cell's content, which it takes, inside the cell's link.
    export type CellLinkSnippet = Snippet<[content: Snippet]>;
</script>

<script lang="ts">
    let { link, children }: { link?: CellLinkSnippet; children: Snippet } = $props();
</script>

{#if link}{@render link(children)}{:else}{@render children()}{/if}
