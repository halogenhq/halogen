<script lang="ts">
    import type { Snippet } from 'svelte';
    import Content from '@/components/content.svelte';
    import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
    import { cn } from '@/lib/cn';
    import type { Content as Said } from '@/types';

    let {
        size,
        icon,
        title,
        titleAs = 'h2',
        description,
        actions,
        end,
        class: className,
    }: {
        // `compact` in a small region, such as a side panel or a widget.
        size?: 'compact';
        icon?: Snippet;
        title: Said;
        // `p` where a heading names the region already.
        titleAs?: 'h2' | 'h3' | 'p';
        description?: Said;
        actions?: Snippet;
        // What follows the actions, such as a render hook's content.
        end?: Snippet;
        class?: string;
    } = $props();
</script>

<Empty data-halogen-empty-state="" class={cn(size !== 'compact' && 'py-12', className)}>
    <EmptyHeader>
        {#if icon}<EmptyMedia variant="icon" aria-hidden="true">{@render icon()}</EmptyMedia>{/if}
        <EmptyTitle>
            <svelte:element this={titleAs}><Content of={title} /></svelte:element>
        </EmptyTitle>
        {#if description}
            <EmptyDescription><Content of={description} /></EmptyDescription>
        {/if}
    </EmptyHeader>
    {#if actions}
        <EmptyContent class="flex-row flex-wrap justify-center">{@render actions()}</EmptyContent>
    {/if}
    {@render end?.()}
</Empty>
