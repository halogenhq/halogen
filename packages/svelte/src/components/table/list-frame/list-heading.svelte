<script lang="ts">
    import type { HeadingLevel } from './context';

    let {
        level = 'h2',
        heading,
        description,
    }: { heading?: string | null; description?: string | null; level?: HeadingLevel } = $props();
</script>

{#if heading}
    <svelte:element this={level} class="text-base font-medium">{heading}</svelte:element>
{/if}
{#if description}
    <p class="text-sm text-muted-foreground">{description}</p>
{/if}
