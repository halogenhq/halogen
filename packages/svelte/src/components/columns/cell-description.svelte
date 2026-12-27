<script lang="ts">
    import type { Snippet } from 'svelte';
    import { CELL_DESCRIPTION, CELL_ITEMS } from '@/components/columns/text-column';
    import { cn } from '@/lib/cn';

    // The value alone, or over the muted line that describes it.
    let { text, children }: { text?: string; children: Snippet } = $props();
</script>

{#if text}
    <span class={cn('inline-flex flex-col', CELL_ITEMS)}>
        {@render children()}
        <span data-cell-description="" class={cn('text-xs text-muted-foreground', CELL_DESCRIPTION)}>
            <bdi>{text}</bdi>
        </span>
    </span>
{:else}
    {@render children()}
{/if}
