<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { Item } from '@/components/ui/item';
    import { cn } from '@/lib/cn';

    // A file's place in the list.
    let {
        layout,
        class: className,
        children: file,
        ...props
    }: Omit<SvelteHTMLElements['li'], 'children' | 'class'> & {
        layout: string;
        class?: string;
        children: Snippet;
    } = $props();
</script>

{#if layout === 'avatar'}
    <li {...props} class={cn('relative size-18 shrink-0', className)}>{@render file()}</li>
{:else}
    <Item variant="outline" size={layout === 'grid' ? 'xs' : 'sm'} class={className}>
        {#snippet render({ props: item })}<li {...item} {...props}>{@render file()}</li>{/snippet}
    </Item>
{/if}
