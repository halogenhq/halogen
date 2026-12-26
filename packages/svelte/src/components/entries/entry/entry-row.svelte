<script lang="ts">
    import type { Snippet } from 'svelte';
    import { cn } from '@/lib/cn';

    // The value alone, or with what stands beside it.
    let { beside, fills, children }: { beside: Snippet | false; fills: boolean; children: Snippet } = $props();
</script>

{#if beside}
    <div class="flex min-w-0 items-start gap-1">
        <div class={cn('min-w-0', fills && 'flex-1')}>{@render children()}</div>
        {@render beside()}
    </div>
{:else}
    {@render children()}
{/if}
