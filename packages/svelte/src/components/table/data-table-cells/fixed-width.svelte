<script lang="ts">
    import type { Snippet } from 'svelte';

    // A cell grows to fit its content, so the content of a column of a fixed width, which includes the cell's padding, is cut
    // at that width.
    let { width, children }: { width: number | undefined; children: Snippet } = $props();
</script>

{#if width !== undefined}
    <div class="truncate" style:max-width={`calc(${width}px - 2 * var(--cell-padding))`}>
        {@render children()}
    </div>
{:else}
    {@render children()}
{/if}
