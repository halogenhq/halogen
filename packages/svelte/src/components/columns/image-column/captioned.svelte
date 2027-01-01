<script lang="ts">
    import type { Snippet } from 'svelte';

    // A caption breaks at its picture's width, which a small picture's would leave without room.
    let { caption, children }: { caption?: string; children: Snippet } = $props();
</script>

{#if caption}
    <span class="inline-flex min-w-32 shrink-0 flex-col items-start gap-1">
        {@render children()}
        <span class="w-0 min-w-full text-xs break-words whitespace-pre-line text-muted-foreground">{caption}</span>
    </span>
{:else}
    {@render children()}
{/if}
