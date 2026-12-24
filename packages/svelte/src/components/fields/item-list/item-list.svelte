<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { SvelteHTMLElements } from 'svelte/elements';
    import { SortableList } from '@/components/fields/sortable';
    import type { DrawnItem } from '@/components/fields/sortable/parts';

    // In the order that a move shows. The `render` snippet draws the list as another element, such as a table's body.
    let {
        keys,
        reorderable,
        orientation,
        onReorder,
        render,
        item,
        ...props
    }: Omit<SvelteHTMLElements['div'], 'children'> & {
        keys: string[];
        reorderable: boolean;
        orientation?: 'vertical' | 'grid';
        onReorder: (order: string[]) => void;
        render?: DrawnItem;
        item: Snippet<[index: number, key: string, sortable: boolean]>;
    } = $props();
</script>

{#snippet fixed()}
    {#each keys as key, index (key)}{@render item(index, key, false)}{/each}
{/snippet}

{#if reorderable}
    <SortableList {...props} {keys} {orientation} {onReorder} {render}>
        {#snippet children(order)}
            {#each order as key (key)}
                {#if keys.includes(key)}{@render item(keys.indexOf(key), key, true)}{/if}
            {/each}
        {/snippet}
    </SortableList>
{:else if render}
    {@render render({ props, children: fixed })}
{:else}
    <div {...props}>{@render fixed()}</div>
{/if}
