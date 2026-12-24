<script lang="ts">
    import type { Snippet } from 'svelte';

    // Draws its content in another element of the page while there is one, where it keeps its owner's state and context.
    // The element that moves takes no room of its own.
    let { to, children }: { to: HTMLElement | null; children: Snippet } = $props();

    function move(element: HTMLElement) {
        to?.append(element);
        // A block around the portal that goes takes only what is left in its place.
        return () => element.remove();
    }
</script>

{#if to}<div class="contents" {@attach move}>{@render children()}</div>{/if}
