<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';

    // A control that `fills` its cell takes a width that the column sets, or its own in a column that its content sizes.
    let {
        error,
        fills = false,
        children,
    }: { error: string | undefined; fills?: boolean; children: Snippet } = $props();
</script>

<span class={cn('inline-flex max-w-full min-w-0 flex-col gap-1', fills && 'group-[:not([data-fluid])]/cell:w-full')}>
    {@render children()}
    {#if error}<span role="alert" class="text-xs text-destructive">{error}</span>{/if}
</span>
