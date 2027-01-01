<script lang="ts">
    import type { HeadingLevel } from '@halogenhq/core/table';
    import { cn } from '@/lib/cn';

    let {
        level = 'h2',
        inCard = false,
        heading,
        description,
    }: {
        heading?: string | null;
        description?: string | null;
        level?: HeadingLevel;
        // In its card, of a widget's size.
        inCard?: boolean;
    } = $props();
</script>

{#if heading}
    <svelte:element this={level} class={cn('font-medium', inCard ? 'text-sm' : 'text-base')}>{heading}</svelte:element>
{/if}
{#if description}
    <p class="text-sm text-muted-foreground">{description}</p>
{/if}
