<script lang="ts">
    import type { Snippet } from 'svelte';

    // The value alone, or with what stands beside it.
    let { beside, children }: { beside: Snippet | false; children: Snippet } = $props();
</script>

{#if beside}
    <div class="flex min-w-0 items-start gap-1">
        <div class="min-w-0">{@render children()}</div>
        {@render beside()}
    </div>
{:else}
    {@render children()}
{/if}
