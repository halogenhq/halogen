<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';

    // A control that `fills` its cell takes a width that the column sets, or its own in a column that its content sizes. In
    // a card, its text stands on its label's line.
    let {
        error,
        fills = false,
        children,
    }: { error: string | undefined; fills?: boolean; children: Snippet } = $props();
</script>

<span
    class={cn(
        'inline-flex max-w-full min-h-lh min-w-0 flex-col justify-center gap-1 align-top',
        fills && 'in-[dd]:align-baseline group-[:not([data-fluid])]/cell:w-full',
    )}
>
    {@render children()}
    {#if error}<span role="alert" class="text-xs text-destructive">{error}</span>{/if}
</span>
