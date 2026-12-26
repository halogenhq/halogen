<script lang="ts">
    import type { Snippet } from 'svelte';

    let { title, children }: { title?: string; children: Snippet } = $props();
    const id = $props.id();
</script>

{#if title}
    <section aria-labelledby={id} class="flex flex-col gap-3">
        <h2 {id} class="text-sm font-medium wrap-anywhere text-muted-foreground">{title}</h2>
        {@render children()}
    </section>
{:else}
    {@render children()}
{/if}
