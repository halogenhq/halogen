<script lang="ts">
    import type { Snippet } from 'svelte';
    import { Card, CardFooter } from '@/components/ui/card';
    import { cn } from '@/lib/cn';
    import { useInCard, type SectionVariant } from './context';

    // The registry's card, or the content alone in a `flat` section and inside a card, whose surface and inset it keeps.
    // Its overflow shows, since a rich editor's toolbar inside it sticks to the window. A footer in a card inside this
    // one would take this one's bottom inset, so it keeps its own.
    let {
        variant = 'card',
        footer,
        class: className,
        children,
    }: { variant?: SectionVariant; footer?: Snippet; class?: string; children?: Snippet } = $props();
    const inCard = useInCard();
</script>

{#if inCard || variant === 'flat'}
    <div class="flex min-w-0 flex-col gap-4 text-sm [--card-spacing:0px]">
        {@render children?.()}
        {#if footer}<div class="flex flex-wrap items-center gap-2">{@render footer()}</div>{/if}
    </div>
{:else}
    <Card
        data-halogen-card=""
        size={variant === 'compact' ? 'sm' : 'default'}
        class={cn('overflow-visible', !footer && 'has-data-[slot=card-footer]:pb-(--card-spacing)', className)}
    >
        {@render children?.()}
        {#if footer}<CardFooter class="flex-wrap gap-2">{@render footer()}</CardFooter>{/if}
    </Card>
{/if}
