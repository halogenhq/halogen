<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { SortableItem } from '@/components/fields/sortable';
    import type { DrawnItem } from '@/components/fields/sortable/parts';

    // A `SortableItem` in a list that reorders, or a plain element, which the `render` snippet draws as another.
    let {
        value,
        sortable,
        render,
        children: content,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children' | 'class' | 'id'> & {
        id?: string;
        value: string;
        sortable: boolean;
        class?: string;
        render?: DrawnItem;
        children: Snippet;
    } = $props();
</script>

{#if sortable}
    <SortableItem {...props} {value} data-item="" {render}>{@render content()}</SortableItem>
{:else if render}
    {@render render({ props: { ...props, 'data-item': '' }, children: content })}
{:else}
    <div {...props} data-item="">{@render content()}</div>
{/if}
