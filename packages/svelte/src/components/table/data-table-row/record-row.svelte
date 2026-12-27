<script lang="ts">
    import type { Snippet } from 'svelte';
    import type { HTMLAttributes } from 'svelte/elements';
    import { TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { Row } from './parts';

    // `index` is the row's among those that the table shows. Core's `record-row` pattern draws the focus ring on the cells,
    // above the pinned ones.
    let {
        class: className,
        value,
        index,
        children: cells,
        ...props
    }: Omit<HTMLAttributes<HTMLTableRowElement>, 'value' | 'class' | 'id'> & {
        value: string;
        index: number;
        class?: string;
        children: Snippet;
    } = $props();
</script>

<Row {...props} class={cn('record-row transition-none', className)} {value} {index}>
    {#snippet render({ props: row, state, children })}
        <TableRow {...row}>{@render children?.(state)}</TableRow>
    {/snippet}
    {@render cells()}
</Row>
